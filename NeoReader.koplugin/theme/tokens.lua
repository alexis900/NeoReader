-- NeoReader visual tokens: black & white, geometric, E-Ink first.

local Blitbuffer = require("ffi/blitbuffer")
local Device = require("device")

local Screen = Device.screen

local Tokens = {
    fg = Blitbuffer.COLOR_BLACK,
    bg = Blitbuffer.COLOR_WHITE,

    app_name = "NeoReader",
    version = "0.2.0",

    font_title = 42,
    font_card_title = 24,
    font_body = 20,
    font_meta = 15,
    font_section = 14,

    margin = Screen:scaleBySize(24),
    card_padding = Screen:scaleBySize(18),
    space_xs = Screen:scaleBySize(4),
    space_sm = Screen:scaleBySize(10),
    space_md = Screen:scaleBySize(18),
    space_lg = Screen:scaleBySize(28),
    space_xl = Screen:scaleBySize(44),

    border = Screen:scaleBySize(1),
    border_thick = Screen:scaleBySize(2),
    button_padding = Screen:scaleBySize(14),
    button_padding_sm = Screen:scaleBySize(10),
    button_font_size = 22,
    button_font_size_sm = 19,
    grid_gap = Screen:scaleBySize(10),
}

return Tokens
