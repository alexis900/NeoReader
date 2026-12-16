-- Automated button audit for NeoReader (development only).
-- Triggered with NEOREADER_SELFTEST=buttons. It walks the actual widget tree,
-- sends synthetic tap gestures through UIManager (same path as real input),
-- and checks that each visible button produces the expected screen/action.

local Device = require("device")
local Event = require("ui/event")
local Geom = require("ui/geometry")
local UIManager = require("ui/uimanager")
local logger = require("logger")
local _ = require("i18n")

local M = {}

local plugin
local queue = {}
local state = {}
local passed, failed = 0, 0

local function topWidget()
    local stack = UIManager._window_stack
    local window = stack and stack[#stack]
    return window and window.widget
end

local function collectWidgets(root, predicate, out, seen)
    out = out or {}
    seen = seen or {}
    if type(root) ~= "table" or seen[root] then return out end
    seen[root] = true
    if predicate(root) then table.insert(out, root) end
    for child_index, child in ipairs(root) do
        collectWidgets(child, predicate, out, seen)
    end
    return out
end

local function allButtons(root)
    return collectWidgets(root, function(w)
        return type(w) == "table"
            and type(w.callback) == "function"
            and type(w.dimen) == "table"
            and type(w.dimen.w) == "number"
            and type(w.dimen.h) == "number"
            and (type(w.text) == "string" or type(w.icon) == "string")
            and not w.hidden
    end)
end

local function labelOf(w)
    if w.text then return w.text end
    if w.icon then return "icon:" .. tostring(w.icon) end
    return "?"
end

local function findButton(root, label)
    for button_index, w in ipairs(allButtons(root)) do
        if w.text == label then return w end
    end
end

local function findButtonPrefix(root, prefix)
    for button_index, w in ipairs(allButtons(root)) do
        if type(w.text) == "string" and w.text:sub(1, #prefix) == prefix then
            return w
        end
    end
end

local function findIcon(root, icon)
    for button_index, w in ipairs(allButtons(root)) do
        if w.icon == icon then return w end
    end
end

local function findFirstActionButton(root)
    for button_index, w in ipairs(allButtons(root)) do
        if w.text and w.text ~= _("common.back") then return w end
    end
end

local function findFileMenuItem(root)
    return collectWidgets(root, function(w)
        return type(w) == "table"
            and type(w.onTapSelect) == "function"
            and type(w.entry) == "table"
            and w.entry.is_file
            and type(w.entry.path) == "string"
            and type(w.dimen) == "table"
            and type(w.dimen.w) == "number"
            and type(w.dimen.h) == "number"
    end)[1]
end

local function tap(widget)
    if not widget or not widget.dimen then
        logger.err("NeoReader selftest: TAP missing widget")
        return false
    end
    local x = widget.dimen.x + math.floor(widget.dimen.w / 2)
    local y = widget.dimen.y + math.floor(widget.dimen.h / 2)
    logger.info("NeoReader selftest: TAP", labelOf(widget),
        string.format("at %d,%d (%dx%d)", x, y, widget.dimen.w, widget.dimen.h))
    UIManager:sendEvent(Event:new("Gesture", {
        ges = "tap",
        pos = Geom:new{ x = x, y = y },
    }))
    return true
end

local function check(name, condition, detail)
    if condition then
        passed = passed + 1
        logger.info("NeoReader selftest: PASS", name)
    else
        failed = failed + 1
        logger.err("NeoReader selftest: FAIL", name, tostring(detail or ""))
    end
end

local function logButtons(screen_name, root)
    local buttons = allButtons(root)
    logger.info("NeoReader selftest: buttons in", screen_name, #buttons)
    for button_index, w in ipairs(buttons) do
        logger.info("NeoReader selftest:   -", labelOf(w))
    end
end

local function add(delay, name, fn)
    table.insert(queue, { delay = delay, name = name, fn = fn })
end

local function processQueue(index)
    local item = queue[index]
    if not item then
        logger.info("NeoReader selftest: DONE",
            "PASS=" .. tostring(passed), "FAIL=" .. tostring(failed))
        return
    end
    UIManager:scheduleIn(item.delay, function()
        local ok, err = xpcall(item.fn, debug.traceback)
        if not ok then
            failed = failed + 1
            logger.err("NeoReader selftest: EXCEPTION", item.name, err)
        end
        processQueue(index + 1)
    end)
end

local function prefixOf(fmt)
    return (fmt:gsub("%%s", ""))
end

local function setupSteps()
    add(1.0, "home buttons", function()
        local root = topWidget()
        check("home is top", root == plugin.home)
        logButtons("home", root)
        local required = {
            _("home.library"), _("home.collections"), _("home.progress"),
            _("home.bookmarks"), _("home.settings"),
        }
        for label_index, label in ipairs(required) do
            check("home has button " .. label, findButton(root, label) ~= nil)
        end
        if findButton(root, _("home.open_book")) then
            check("home has open book button", true)
        else
            logger.info("NeoReader selftest: no recent book button")
        end
    end)

    -- Library: open, inspect, home icon, close icon, file item
    add(0.5, "library open", function()
        local b = findButton(topWidget(), _("home.library"))
        check("tap Biblioteca", tap(b))
    end)
    add(1.0, "library opened", function()
        check("library opened", plugin.library ~= nil and topWidget() == plugin.library)
        logButtons("library", topWidget())
    end)
    add(0.4, "library home icon", function()
        local b = findIcon(topWidget(), "home")
        check("library has home icon", b ~= nil)
        check("tap library home icon", tap(b))
    end)
    add(1.0, "library home closed", function()
        check("library home icon returns home", plugin.library == nil and topWidget() == plugin.home)
    end)
    add(0.4, "library reopen close icon", function()
        check("tap Biblioteca again", tap(findButton(topWidget(), _("home.library"))))
    end)
    add(1.0, "library close icon", function()
        check("library reopened", plugin.library ~= nil and topWidget() == plugin.library)
        local b = findIcon(topWidget(), "close")
        check("library has close icon", b ~= nil)
        check("tap library close icon", tap(b))
    end)
    add(1.0, "library close icon returns home", function()
        check("library close icon returns home", plugin.library == nil and topWidget() == plugin.home)
    end)
    add(0.4, "library reopen file", function()
        check("tap Biblioteca for file", tap(findButton(topWidget(), _("home.library"))))
    end)
    add(1.0, "library tap file", function()
        check("library reopened for file", plugin.library ~= nil and topWidget() == plugin.library)
        local item = findFileMenuItem(topWidget())
        check("library has file item", item ~= nil)
        if item then
            logger.info("NeoReader selftest: file item", item.entry.path)
        end
        check("tap library file item", tap(item))
    end)
    add(2.0, "reader from library", function()
        local ReaderUI = require("apps/reader/readerui")
        check("library item opens ReaderUI", ReaderUI.instance ~= nil)
        if ReaderUI.instance then ReaderUI.instance:onHome() end
    end)
    add(2.0, "home after library reader", function()
        check("closing library reader returns home", plugin.home ~= nil and topWidget() == plugin.home)
    end)

    -- Collections
    add(0.5, "collections open", function()
        check("tap Colecciones", tap(findButton(topWidget(), _("home.collections"))))
    end)
    add(1.0, "collections inspect and open collection", function()
        check("collections opened", plugin.collections ~= nil and topWidget() == plugin.collections)
        logButtons("collections", topWidget())
        local first = findFirstActionButton(topWidget())
        check("collections has collection button", first ~= nil)
        check("tap first collection", tap(first))
    end)
    add(1.0, "collection detail back", function()
        check("collection detail opened", plugin.collection ~= nil and topWidget() == plugin.collection)
        logButtons("collection", topWidget())
        local back = findButton(topWidget(), _("common.back"))
        check("collection has Volver", back ~= nil)
        check("tap collection Volver", tap(back))
    end)
    add(1.0, "collections back home", function()
        check("collection back shows collections",
            plugin.collection == nil and plugin.collections ~= nil and topWidget() == plugin.collections)
        local back = findButton(topWidget(), _("common.back"))
        check("collections has Volver", back ~= nil)
        check("tap collections Volver", tap(back))
    end)
    add(1.0, "collections returned home", function()
        check("collections back shows home",
            plugin.collections == nil and plugin.home ~= nil and topWidget() == plugin.home)
    end)

    -- Progress
    add(0.5, "progress open", function()
        check("tap Progreso", tap(findButton(topWidget(), _("home.progress"))))
    end)
    add(1.0, "progress inspect and open item", function()
        check("progress opened", plugin.progress ~= nil and topWidget() == plugin.progress)
        logButtons("progress", topWidget())
        local first = findFirstActionButton(topWidget())
        check("progress has item button", first ~= nil)
        check("tap progress item", tap(first))
    end)
    add(2.0, "reader from progress", function()
        local ReaderUI = require("apps/reader/readerui")
        check("progress item opens ReaderUI", ReaderUI.instance ~= nil)
        if ReaderUI.instance then ReaderUI.instance:onHome() end
    end)
    add(2.0, "home after progress reader", function()
        check("closing progress reader returns home", plugin.home ~= nil and topWidget() == plugin.home)
    end)
    add(0.4, "progress reopen back", function()
        check("tap Progreso again", tap(findButton(topWidget(), _("home.progress"))))
    end)
    add(1.0, "progress back", function()
        check("progress reopened", plugin.progress ~= nil and topWidget() == plugin.progress)
        local back = findButton(topWidget(), _("common.back"))
        check("progress has Volver", back ~= nil)
        check("tap progress Volver", tap(back))
    end)
    add(1.0, "progress returns home", function()
        check("progress back shows home", plugin.progress == nil and topWidget() == plugin.home)
    end)

    -- Bookmarks
    add(0.5, "bookmarks open", function()
        check("tap Marcadores", tap(findButton(topWidget(), _("home.bookmarks"))))
    end)
    add(1.0, "bookmarks inspect and tap item", function()
        check("bookmarks opened", plugin.bookmarks ~= nil and topWidget() == plugin.bookmarks)
        logButtons("bookmarks", topWidget())
        local first = findFirstActionButton(topWidget())
        state.bookmark_item = first ~= nil
        if first then
            check("tap bookmarks item", tap(first))
        else
            local back = findButton(topWidget(), _("common.back"))
            check("bookmarks has Volver", back ~= nil)
            check("tap bookmarks Volver", tap(back))
        end
    end)
    add(2.0, "bookmarks after action", function()
        if state.bookmark_item then
            local ReaderUI = require("apps/reader/readerui")
            check("bookmarks item opens ReaderUI", ReaderUI.instance ~= nil)
            if ReaderUI.instance then ReaderUI.instance:onHome() end
        else
            check("bookmarks back shows home", plugin.bookmarks == nil and topWidget() == plugin.home)
        end
    end)
    add(2.0, "bookmarks finalized", function()
        if state.bookmark_item then
            check("closing bookmarks reader returns home", plugin.home ~= nil and topWidget() == plugin.home)
            add(0.4, "bookmarks reopen back", function()
                check("tap Marcadores again", tap(findButton(topWidget(), _("home.bookmarks"))))
            end)
            add(1.0, "bookmarks back", function()
                check("bookmarks reopened", plugin.bookmarks ~= nil and topWidget() == plugin.bookmarks)
                local back = findButton(topWidget(), _("common.back"))
                check("bookmarks has Volver 2", back ~= nil)
                check("tap bookmarks Volver 2", tap(back))
            end)
        else
            check("bookmarks already returned home", plugin.home ~= nil and topWidget() == plugin.home)
        end
    end)

    -- Settings
    add(0.5, "settings open", function()
        check("tap Ajustes", tap(findButton(topWidget(), _("home.settings"))))
    end)
    add(1.0, "settings inspect", function()
        check("settings opened", plugin.settings ~= nil and topWidget() == plugin.settings)
        logButtons("settings", topWidget())
        state.autostart_before = G_reader_settings:nilOrTrue("neoreader_autostart")
        local b = findButtonPrefix(topWidget(), prefixOf(_("settings.autostart")))
        check("settings has autostart button", b ~= nil)
        check("tap autostart", tap(b))
    end)
    add(1.0, "settings autostart toggled", function()
        check("autostart toggled",
            G_reader_settings:nilOrTrue("neoreader_autostart") ~= state.autostart_before)
        local b = findButtonPrefix(topWidget(), prefixOf(_("settings.autostart")))
        check("tap autostart again", tap(b))
    end)
    add(1.0, "settings autostart restored", function()
        check("autostart restored",
            G_reader_settings:nilOrTrue("neoreader_autostart") == state.autostart_before)
        state.night_before = G_reader_settings:isTrue("night_mode")
        local b = findButtonPrefix(topWidget(), prefixOf(_("settings.night_mode")))
        check("settings has night mode button", b ~= nil)
        check("tap night mode", tap(b))
    end)
    add(1.0, "settings night toggled", function()
        check("night mode toggled",
            G_reader_settings:isTrue("night_mode") ~= state.night_before)
        local b = findButtonPrefix(topWidget(), prefixOf(_("settings.night_mode")))
        check("tap night mode again", tap(b))
    end)
    add(1.0, "settings night restored", function()
        check("night mode restored",
            G_reader_settings:isTrue("night_mode") == state.night_before)
        local b = findButton(topWidget(), _("common.back"))
        check("settings has Volver", b ~= nil)
        check("tap settings Volver", tap(b))
    end)
    add(1.0, "settings returns home", function()
        check("settings back shows home", plugin.settings == nil and topWidget() == plugin.home)
    end)

    -- Home open recent book
    add(0.5, "home open book", function()
        local b = findButton(topWidget(), _("home.open_book"))
        state.home_book_tapped = b ~= nil
        if b then
            check("tap home open book", tap(b))
        else
            logger.info("NeoReader selftest: no recent book to open")
        end
    end)
    add(2.0, "reader from home", function()
        if state.home_book_tapped then
            local ReaderUI = require("apps/reader/readerui")
            check("home open book opens ReaderUI", ReaderUI.instance ~= nil)
            if ReaderUI.instance then ReaderUI.instance:onHome() end
        end
    end)
    add(2.0, "final home", function()
        if state.home_book_tapped then
            check("final home visible", plugin.home ~= nil and topWidget() == plugin.home)
        else
            check("ui still alive at home", plugin.home ~= nil)
        end
        logger.info("NeoReader selftest: SUMMARY", "PASS=" .. tostring(passed), "FAIL=" .. tostring(failed))
    end)
end

function M.run(plugin_instance)
    if M._started then return end
    M._started = true
    plugin = plugin_instance
    state.home_book_tapped = false
    setupSteps()
    processQueue(1)
end

return M
