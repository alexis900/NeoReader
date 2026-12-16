-- NeoReader Settings screen.
-- v0.1.0: read-only environment info plus a working auto-start toggle.

local Button = require("ui/widget/button")
local Device = require("device")
local Font = require("ui/font")
local FrameContainer = require("ui/widget/container/framecontainer")
local Geom = require("ui/geometry")
local InputContainer = require("ui/widget/container/inputcontainer")
local LineWidget = require("ui/widget/linewidget")
local TextWidget = require("ui/widget/textwidget")
local UIManager = require("ui/uimanager")
local VerticalGroup = require("ui/widget/verticalgroup")
local VerticalSpan = require("ui/widget/verticalspan")
local logger = require("logger")

local Tokens = require("theme/tokens")
local _ = require("i18n")

local Screen = Device.screen

local Settings = InputContainer:extend{
    covers_fullscreen = true,
}

local function text_widget(text, size, bold, max_width)
    return TextWidget:new{
        text = text,
        face = Font:getFace("cfont", size),
        bold = bold or false,
        padding = 0,
        fgcolor = Tokens.fg,
        max_width = max_width,
    }
end

local function row(label, value, width)
    local g = VerticalGroup:new{ align = "left" }
    table.insert(g, text_widget(label, Tokens.font_section, true, width))
    table.insert(g, VerticalSpan:new{ width = Tokens.space_xs })
    table.insert(g, text_widget(tostring(value), Tokens.font_body, false, width))
    return g
end

local function neo_button(label, width, callback, show_parent)
    return Button:new{
        text = label,
        width = width,
        callback = callback,
        show_parent = show_parent,
        bordersize = Tokens.border_thick,
        padding = Tokens.button_padding,
        text_font_face = "cfont",
        text_font_size = Tokens.button_font_size,
        text_font_bold = true,
        align = "center",
    }
end

function Settings:init()
    self.dimen = Screen:getSize()
    self.show_parent = self

    local screen_w, screen_h = Screen:getWidth(), Screen:getHeight()
    local content_w = screen_w - 2 * Tokens.margin
    local inner_w = content_w - 2 * Tokens.card_padding

    local version = "v2026.07.1"
    local ok_v, Version = pcall(require, "version")
    if ok_v and Version and Version.getCurrentRevision then
        local ok_r, rev = pcall(function() return Version:getCurrentRevision() end)
        if ok_r and rev then version = rev end
    end

    local function autostart_label()
        local on = G_reader_settings:nilOrTrue("neoreader_autostart")
        return _("settings.autostart", on and _("settings.enabled") or _("settings.disabled"))
    end

    local function night_mode_label()
        local on = G_reader_settings:isTrue("night_mode")
        return _("settings.night_mode", on and _("settings.enabled") or _("settings.disabled"))
    end

    local group = VerticalGroup:new{ align = "left" }
    table.insert(group, VerticalSpan:new{ width = Tokens.space_lg })
    table.insert(group, text_widget(_("settings.title"), Tokens.font_title, true, content_w))
    table.insert(group, VerticalSpan:new{ width = Tokens.space_xs })
    table.insert(group, text_widget("NeoReader " .. Tokens.version, Tokens.font_body, false, content_w))
    table.insert(group, VerticalSpan:new{ width = Tokens.space_md })
    table.insert(group, LineWidget:new{
        dimen = Geom:new{ w = content_w, h = Tokens.border_thick },
        background = Tokens.fg,
        style = "solid",
    })
    table.insert(group, VerticalSpan:new{ width = Tokens.space_lg })

    local card_group = VerticalGroup:new{ align = "left" }
    table.insert(card_group, row(_("settings.device"), Device.model or "Kindle", inner_w))
    table.insert(card_group, VerticalSpan:new{ width = Tokens.space_md })
    table.insert(card_group, row(_("settings.screen"), string.format("%d × %d", screen_w, screen_h), inner_w))
    table.insert(card_group, VerticalSpan:new{ width = Tokens.space_md })
    table.insert(card_group, row(_("settings.engine"), "KOReader " .. tostring(version), inner_w))
    table.insert(card_group, VerticalSpan:new{ width = Tokens.space_md })
    table.insert(card_group, row(_("settings.theme"), _("settings.theme_value"), inner_w))

    table.insert(group, FrameContainer:new{
        width = content_w,
        padding = Tokens.card_padding,
        margin = 0,
        bordersize = Tokens.border,
        color = Tokens.fg,
        background = Tokens.bg,
        card_group,
    })

    table.insert(group, VerticalSpan:new{ width = Tokens.space_lg })
    table.insert(group, text_widget(_("settings.controls"), Tokens.font_section, true, content_w))
    table.insert(group, VerticalSpan:new{ width = Tokens.space_sm })

    local autostart_btn
    autostart_btn = neo_button(autostart_label(), content_w, function()
        local new_value = not G_reader_settings:nilOrTrue("neoreader_autostart")
        G_reader_settings:saveSetting("neoreader_autostart", new_value)
        pcall(function() G_reader_settings:flush() end)
        local label = autostart_label()
        logger.info("NeoReader: autostart toggled", new_value and "on" or "off")
        autostart_btn:setText(label, content_w)
        UIManager:setDirty(self, "ui")
    end, self)
    table.insert(group, autostart_btn)
    table.insert(group, VerticalSpan:new{ width = Tokens.space_sm })

    local night_btn
    night_btn = neo_button(night_mode_label(), content_w, function()
        local was_night = G_reader_settings:isTrue("night_mode")
        Screen:toggleNightMode()
        UIManager:setDirty("all", "full")
        UIManager:ToggleNightMode(not was_night)
        G_reader_settings:saveSetting("night_mode", not was_night)
        pcall(function() G_reader_settings:flush() end)
        logger.info("NeoReader: night mode toggled", was_night and "off" or "on")
        night_btn:setText(night_mode_label(), content_w)
        UIManager:setDirty(self, "ui")
    end, self)
    table.insert(group, night_btn)

    table.insert(group, VerticalSpan:new{ width = Tokens.space_lg })
    table.insert(group, neo_button(_("common.back"), content_w, function()
        if self.on_close then
            self.on_close()
        else
            UIManager:close(self)
        end
    end, self))

    self[1] = FrameContainer:new{
        width = screen_w,
        height = screen_h,
        margin = 0,
        bordersize = 0,
        padding = Tokens.margin,
        background = Tokens.bg,
        group,
    }
end

return Settings
