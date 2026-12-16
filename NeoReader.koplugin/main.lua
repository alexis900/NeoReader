-- NeoReader — plugin entry point
-- Loads inside KOReader's FileManager, shows the NeoReader home screen and
-- exposes a menu action to return to it. Reading engine stays in KOReader.

local UIManager = require("ui/uimanager")
local WidgetContainer = require("ui/widget/container/widgetcontainer")
local logger = require("logger")
local _ = require("i18n")

local App = require("app")

local NeoReader = WidgetContainer:extend{
    name = "neoreader",
    is_doc_only = false,
}

function NeoReader:init()
    self._auto_home_done = false

    -- FileManager only: add a menu entry to reopen NeoReader Home.
    if self.ui and not self.ui.document and self.ui.menu
            and self.ui.menu.registerToMainMenu then
        self.ui.menu:registerToMainMenu(self)
    end

    self:onDispatcherRegisterActions()
    logger.info("NeoReader: plugin initialized")
end

function NeoReader:onDispatcherRegisterActions()
    if NeoReader._action_registered then return end
    local ok, Dispatcher = pcall(require, "dispatcher")
    if ok and Dispatcher then
        Dispatcher:registerAction("neoreader_home", {
            category = "none",
            event = "OpenNeoReader",
            title = _("menu.open_neoreader"),
            general = true,
        })
        NeoReader._action_registered = true
    end
end

function NeoReader:addToMainMenu(menu_items)
    if self.ui and self.ui.document then return end
    menu_items.neoreader_home = {
        text = _("menu.open_neoreader"),
        sorting_hint = "tools",
        callback = function()
            App.showHome(self)
        end,
    }
end

function NeoReader:onOpenNeoReader()
    App.showHome(self)
end

-- FileManager emits Show when it becomes visible. Delay one tick so its
-- layout exists underneath the NeoReader Home before we stack on top.
function NeoReader:onShow()
    if self.ui and self.ui.document then return end
    if self._auto_home_done then return end
    if not G_reader_settings:nilOrTrue("neoreader_autostart") then return end

    self._auto_home_done = true
    UIManager:scheduleIn(0.2, function()
        if self.ui and self.ui.file_chooser then
            App.showHome(self)
        end
    end)
end

function NeoReader:onCloseWidget()
    App.closeOwnedWindows(self)
end

return NeoReader
