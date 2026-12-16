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
    UIManager:scheduleIn(2, function()
        local ok, err = pcall(function()
            Device.screen:shot(path)
        end)
        logger.info("NeoReader: screenshot", path, ok and "ok" or tostring(err))
    end)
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
        on_open_settings = function()
            App.openSettings(plugin)
        end,
    }
    UIManager:show(plugin.home)
    logger.info("NeoReader: home shown")
    screenshotIfRequested()
end

function App.openLibrary(plugin)
    logger.info("NeoReader: open library")
    if plugin.home then
        UIManager:close(plugin.home)
        plugin.home = nil
    end
end

function App.openBook(plugin, file)
    logger.info("NeoReader: open book", tostring(file))
    if plugin.home then
        UIManager:close(plugin.home)
        plugin.home = nil
    end
    local ReaderUI = require("apps/reader/readerui")
    UIManager:nextTick(function()
        ReaderUI:showReader(file)
    end)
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
    if plugin.settings then
        pcall(function() UIManager:close(plugin.settings) end)
        plugin.settings = nil
    end
    if plugin.home then
        pcall(function() UIManager:close(plugin.home) end)
        plugin.home = nil
    end
end

return App
