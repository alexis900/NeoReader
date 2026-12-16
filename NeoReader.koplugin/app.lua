-- NeoReader application coordinator.
-- Owns the lifecycle of NeoReader's own screens; KOReader's UIManager owns
-- the actual window stack.

local Device = require("device")
local UIManager = require("ui/uimanager")
local logger = require("logger")

local App = {}

local function screenshotIfRequested()
    local path = os.getenv("NEOREADER_SCREENSHOT")
    if not path or App._screenshot_scheduled then return end
    App._screenshot_scheduled = true
    UIManager:scheduleIn(2.5, function()
        local ok, err = pcall(function()
            Device.screen:shot(path)
        end)
        logger.info("NeoReader: screenshot", path, ok and "ok" or tostring(err))
    end)
end

local function selftestIfRequested(plugin)
    if os.getenv("NEOREADER_SELFTEST") ~= "buttons" then return end
    local ok, tests = pcall(require, "tests/buttons")
    if ok and tests and tests.run then
        tests.run(plugin)
    else
        logger.err("NeoReader: cannot load button selftest", tostring(tests))
    end
end

local function openScreenIfRequested(plugin)
    local screen = os.getenv("NEOREADER_OPEN_SCREEN")
    if not screen or App._screen_opened then return end
    App._screen_opened = true
    UIManager:scheduleIn(0.5, function()
        logger.info("NeoReader: debug open screen", screen)
        if screen == "settings" then
            App.openSettings(plugin)
        elseif screen == "library" then
            App.openLibrary(plugin)
        elseif screen == "collections" then
            App.openCollections(plugin)
        elseif screen == "collection" then
            App.openCollection(plugin, os.getenv("NEOREADER_COLLECTION_NAME") or "favorites")
        elseif screen == "progress" then
            App.openProgress(plugin)
        elseif screen == "bookmarks" then
            App.openBookmarks(plugin)
        end
    end)
end

local function closeIfShown(widget)
    if widget and UIManager:isWidgetShown(widget) then
        pcall(function() UIManager:close(widget) end)
    end
end

function App.showHome(plugin)
    local Home = require("screens/home")

    if plugin.home and UIManager:isWidgetShown(plugin.home) then
        plugin.home:refresh()
        UIManager:setDirty(plugin.home, "ui")
        return
    end

    plugin.home = Home:new{
        plugin = plugin,
        on_open_book = function(file)
            App.openBook(plugin, file)
        end,
        on_open_library = function()
            App.openLibrary(plugin)
        end,
        on_open_collections = function()
            App.openCollections(plugin)
        end,
        on_open_progress = function()
            App.openProgress(plugin)
        end,
        on_open_bookmarks = function()
            App.openBookmarks(plugin)
        end,
        on_open_settings = function()
            App.openSettings(plugin)
        end,
    }
    UIManager:show(plugin.home)
    logger.info("NeoReader: home shown")
    screenshotIfRequested()
    openScreenIfRequested(plugin)
    selftestIfRequested(plugin)
end

function App.openBook(plugin, file)
    logger.info("NeoReader: open book", tostring(file))
    closeIfShown(plugin.collection)
    plugin.collection = nil
    closeIfShown(plugin.collections)
    plugin.collections = nil
    closeIfShown(plugin.progress)
    plugin.progress = nil
    closeIfShown(plugin.bookmarks)
    plugin.bookmarks = nil
    closeIfShown(plugin.library)
    plugin.library = nil
    closeIfShown(plugin.settings)
    plugin.settings = nil
    if plugin.home then
        closeIfShown(plugin.home)
        plugin.home = nil
    end
    local ReaderUI = require("apps/reader/readerui")
    UIManager:nextTick(function()
        ReaderUI:showReader(file)
    end)
end

function App.openLibrary(plugin)
    logger.info("NeoReader: open library")
    if plugin.library and UIManager:isWidgetShown(plugin.library) then return end
    local Library = require("screens/library")
    plugin.library = Library:new{
        on_back = function()
            if plugin.library then
                UIManager:close(plugin.library)
                plugin.library = nil
            end
        end,
        on_open_book = function(file)
            App.openBook(plugin, file)
        end,
    }
    UIManager:show(plugin.library)
end

function App.openCollections(plugin)
    logger.info("NeoReader: open collections")
    if plugin.collections and UIManager:isWidgetShown(plugin.collections) then return end
    local Collections = require("screens/collections")
    plugin.collections = Collections:new{
        on_back = function()
            if plugin.collections then
                UIManager:close(plugin.collections)
                plugin.collections = nil
            end
        end,
        on_open_collection = function(name)
            App.openCollection(plugin, name)
        end,
    }
    UIManager:show(plugin.collections)
end

function App.openCollection(plugin, name)
    logger.info("NeoReader: open collection", tostring(name))
    if plugin.collection and UIManager:isWidgetShown(plugin.collection) then return end
    local Collection = require("screens/collection")
    plugin.collection = Collection:new{
        collection_name = name,
        on_back = function()
            if plugin.collection then
                UIManager:close(plugin.collection)
                plugin.collection = nil
            end
        end,
        on_open_book = function(file)
            App.openBook(plugin, file)
        end,
    }
    UIManager:show(plugin.collection)
end

function App.openProgress(plugin)
    logger.info("NeoReader: open progress")
    if plugin.progress and UIManager:isWidgetShown(plugin.progress) then return end
    local Progress = require("screens/progress")
    plugin.progress = Progress:new{
        on_back = function()
            if plugin.progress then
                UIManager:close(plugin.progress)
                plugin.progress = nil
            end
        end,
        on_open_book = function(file)
            App.openBook(plugin, file)
        end,
    }
    UIManager:show(plugin.progress)
end

function App.openBookmarks(plugin)
    logger.info("NeoReader: open bookmarks")
    if plugin.bookmarks and UIManager:isWidgetShown(plugin.bookmarks) then return end
    local Bookmarks = require("screens/bookmarks")
    plugin.bookmarks = Bookmarks:new{
        on_back = function()
            if plugin.bookmarks then
                UIManager:close(plugin.bookmarks)
                plugin.bookmarks = nil
            end
        end,
        on_open_book = function(file)
            App.openBook(plugin, file)
        end,
    }
    UIManager:show(plugin.bookmarks)
end

function App.openSettings(plugin)
    logger.info("NeoReader: open settings")
    local Settings = require("screens/settings")
    if plugin.settings and UIManager:isWidgetShown(plugin.settings) then
        UIManager:setDirty(plugin.settings, "ui")
        return
    end
    plugin.settings = Settings:new{
        on_close = function()
            logger.info("NeoReader: close settings")
            if plugin.settings then
                UIManager:close(plugin.settings)
                plugin.settings = nil
            end
        end,
    }
    UIManager:show(plugin.settings)
end

function App.closeOwnedWindows(plugin)
    closeIfShown(plugin.settings)
    plugin.settings = nil
    closeIfShown(plugin.bookmarks)
    plugin.bookmarks = nil
    closeIfShown(plugin.progress)
    plugin.progress = nil
    closeIfShown(plugin.collection)
    plugin.collection = nil
    closeIfShown(plugin.collections)
    plugin.collections = nil
    closeIfShown(plugin.library)
    plugin.library = nil
    closeIfShown(plugin.home)
    plugin.home = nil
end

return App
