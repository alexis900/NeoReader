-- NeoReader Library screen: reuses KOReader FileChooser.

local Blitbuffer = require("ffi/blitbuffer")
local Device = require("device")
local DocumentRegistry = require("document/documentregistry")
local FileChooser = require("ui/widget/filechooser")
local FrameContainer = require("ui/widget/container/framecontainer")
local InputContainer = require("ui/widget/container/inputcontainer")
local TitleBar = require("ui/widget/titlebar")
local lfs = require("libs/libkoreader-lfs")
local _ = require("i18n")

local Screen = Device.screen

local function hasEntries(path)
    if lfs.attributes(path, "mode") ~= "directory" then return false end
    local ok, iter, dir_obj = pcall(lfs.dir, path)
    if not ok then return false end
    for name in iter, dir_obj do
        if name ~= "." and name ~= ".." then return true end
    end
    return false
end

local Library = InputContainer:extend{
    covers_fullscreen = true,
}

function Library:init()
    self.dimen = Screen:getSize()
    self.show_parent = self

    -- FileChooser expects a folder-shortcuts helper when it is not running as
    -- KOReader's own filemanager. Minimal read-only stub for NeoReader.
    self.folder_shortcuts = {
        hasFolderShortcut = function() return false end,
        getShortcutFullName = function() return nil end,
    }

    local title_bar = TitleBar:new{
        width = Screen:getWidth(),
        fullscreen = true,
        align = "center",
        title = _("library.title"),
        subtitle = "",
        left_icon = "home",
        left_icon_tap_callback = function()
            if self.on_back then self.on_back() end
        end,
        right_icon = "close",
        right_icon_tap_callback = function()
            if self.on_back then self.on_back() end
        end,
        show_parent = self,
    }

    local root = G_reader_settings:readSetting("home_dir") or "/mnt/us"
    if not hasEntries(root) then
        if hasEntries("/mnt/us/documents") then
            root = "/mnt/us/documents"
        elseif lfs.attributes("/mnt/us", "mode") == "directory" then
            root = "/mnt/us"
        end
    end
    local file_chooser
    file_chooser = FileChooser:new{
        name = "neoreader_library",
        path = root,
        show_parent = self,
        ui = self,
        custom_title_bar = title_bar,
        file_filter = function(filename)
            return DocumentRegistry:hasProvider(filename)
        end,
        close_callback = function()
            if self.on_back then self.on_back() end
        end,
    }
    file_chooser.on_open_book = self.on_open_book

    function file_chooser:onFileSelect(item)
        if self.on_open_book then
            self.on_open_book(item.path)
        end
        return true
    end

    function file_chooser:onFileHold(item)
        return true
    end

    self.file_chooser = file_chooser
    self[1] = FrameContainer:new{
        padding = 0,
        bordersize = 0,
        background = Blitbuffer.COLOR_WHITE,
        file_chooser,
    }
end

return Library
