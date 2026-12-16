use crate::app::prelude::*;

impl App {
    pub(crate) fn draw_keyboard(
        &self,
        bmp: &mut Bitmap,
        targets: &mut Vec<HitTarget>,
        submit_label: &str,
    ) {
        let content_w = PAGE_W - 2 * MARGIN;
        let layout_y = 800;
        let layout_h = 64;
        self.draw_text(
            bmp,
            self.t("search.layout"),
            MARGIN,
            layout_y + 42,
            26.0,
            true,
            0,
        );
        let es_rect = Rect {
            x: PAGE_W - MARGIN - 194 - 16 - 190,
            y: layout_y,
            w: 190,
            h: layout_h,
        };
        self.draw_choice_button(
            bmp,
            es_rect,
            self.t("search.layout_es"),
            self.settings.keyboard_layout == KeyboardLayout::Es,
            Action::SetKeyboardLayout(KeyboardLayout::Es),
            targets,
        );
        let en_rect = Rect {
            x: PAGE_W - MARGIN - 194,
            y: layout_y,
            w: 194,
            h: layout_h,
        };
        self.draw_choice_button(
            bmp,
            en_rect,
            self.t("search.layout_en"),
            self.settings.keyboard_layout == KeyboardLayout::En,
            Action::SetKeyboardLayout(KeyboardLayout::En),
            targets,
        );

        let gap = 8;
        let key_w = (content_w - 9 * gap) / 10;
        let key_h = 104;
        let key_step = key_h + gap;
        let keyboard_y = 900;

        if self.keyboard_symbols {
            let symbol_rows: [[char; 10]; 3] = [
                ['1', '2', '3', '4', '5', '6', '7', '8', '9', '0'],
                ['-', '_', '=', '+', '(', ')', '/', '@', '#', '€'],
                ['á', 'é', 'í', 'ó', 'ú', 'ü', 'ñ', '¿', '¡', '\''],
            ];
            for (row_index, chars) in symbol_rows.iter().enumerate() {
                let y = keyboard_y + row_index as i32 * key_step;
                for (col, ch) in chars.iter().enumerate() {
                    let rect = Rect {
                        x: MARGIN + col as i32 * (key_w + gap),
                        y,
                        w: key_w,
                        h: key_h,
                    };
                    self.draw_key(bmp, rect, &ch.to_string(), Action::SearchKey(*ch), targets);
                }
            }
            let last_y = keyboard_y + 3 * key_step;
            let letters_rect = Rect {
                x: MARGIN,
                y: last_y,
                w: 170,
                h: key_h,
            };
            self.draw_key(
                bmp,
                letters_rect,
                self.t("search.letters"),
                Action::ToggleKeyboardSymbols,
                targets,
            );
            let comma_rect = Rect {
                x: letters_rect.x + 170 + gap,
                y: last_y,
                w: 100,
                h: key_h,
            };
            self.draw_key(bmp, comma_rect, ",", Action::SearchKey(','), targets);
            let space_rect = Rect {
                x: comma_rect.x + 100 + gap,
                y: last_y,
                w: 440,
                h: key_h,
            };
            self.draw_key(
                bmp,
                space_rect,
                self.t("search.space"),
                Action::SearchKey(' '),
                targets,
            );
            let delete_rect = Rect {
                x: space_rect.x + 440 + gap,
                y: last_y,
                w: 180,
                h: key_h,
            };
            self.draw_key(
                bmp,
                delete_rect,
                self.t("search.delete"),
                Action::SearchBackspace,
                targets,
            );
            let search_rect = Rect {
                x: delete_rect.x + 180 + gap,
                y: last_y,
                w: 170,
                h: key_h,
            };
            self.draw_key(
                bmp,
                search_rect,
                submit_label,
                Action::SearchSubmit,
                targets,
            );
        } else {
            let row0 = ['q', 'w', 'e', 'r', 't', 'y', 'u', 'i', 'o', 'p'];
            let row1 = match self.settings.keyboard_layout {
                KeyboardLayout::Es => ['a', 's', 'd', 'f', 'g', 'h', 'j', 'k', 'l', 'ñ'],
                KeyboardLayout::En => ['a', 's', 'd', 'f', 'g', 'h', 'j', 'k', 'l', '\''],
            };
            let row2_letters = ['z', 'x', 'c', 'v', 'b', 'n', 'm'];
            for (row_index, chars) in [&row0[..], &row1[..]].iter().enumerate() {
                let y = keyboard_y + row_index as i32 * key_step;
                for (col, ch) in chars.iter().enumerate() {
                    let rect = Rect {
                        x: MARGIN + col as i32 * (key_w + gap),
                        y,
                        w: key_w,
                        h: key_h,
                    };
                    let upper = ch.to_uppercase().next().unwrap_or(*ch);
                    let action_ch = if self.keyboard_shift { upper } else { *ch };
                    self.draw_key(
                        bmp,
                        rect,
                        &upper.to_string(),
                        Action::SearchKey(action_ch),
                        targets,
                    );
                }
            }
            let row2_y = keyboard_y + 2 * key_step;
            let shift_rect = Rect {
                x: MARGIN,
                y: row2_y,
                w: 150,
                h: key_h,
            };
            self.draw_icon_key(
                bmp,
                shift_rect,
                Icon::ArrowUp,
                self.keyboard_shift,
                Action::ToggleKeyboardShift,
                targets,
            );
            let letter_start_x = shift_rect.x + 150 + gap;
            let third_w = (content_w - 150 - 150 - 8 * gap) / 7;
            for (col, ch) in row2_letters.iter().enumerate() {
                let rect = Rect {
                    x: letter_start_x + col as i32 * (third_w + gap),
                    y: row2_y,
                    w: third_w,
                    h: key_h,
                };
                let upper = ch.to_uppercase().next().unwrap_or(*ch);
                let action_ch = if self.keyboard_shift { upper } else { *ch };
                self.draw_key(
                    bmp,
                    rect,
                    &upper.to_string(),
                    Action::SearchKey(action_ch),
                    targets,
                );
            }
            let delete_rect = Rect {
                x: PAGE_W - MARGIN - 150,
                y: row2_y,
                w: 150,
                h: key_h,
            };
            self.draw_key(
                bmp,
                delete_rect,
                self.t("search.delete"),
                Action::SearchBackspace,
                targets,
            );
            let last_y = keyboard_y + 3 * key_step;
            let symbols_rect = Rect {
                x: MARGIN,
                y: last_y,
                w: 180,
                h: key_h,
            };
            self.draw_key(
                bmp,
                symbols_rect,
                self.t("search.symbols"),
                Action::ToggleKeyboardSymbols,
                targets,
            );
            let comma_rect = Rect {
                x: symbols_rect.x + 180 + gap,
                y: last_y,
                w: 100,
                h: key_h,
            };
            self.draw_key(bmp, comma_rect, ",", Action::SearchKey(','), targets);
            let space_rect = Rect {
                x: comma_rect.x + 100 + gap,
                y: last_y,
                w: 500,
                h: key_h,
            };
            self.draw_key(
                bmp,
                space_rect,
                self.t("search.space"),
                Action::SearchKey(' '),
                targets,
            );
            let period_rect = Rect {
                x: space_rect.x + 500 + gap,
                y: last_y,
                w: 100,
                h: key_h,
            };
            self.draw_key(bmp, period_rect, ".", Action::SearchKey('.'), targets);
            let search_rect = Rect {
                x: period_rect.x + 100 + gap,
                y: last_y,
                w: 180,
                h: key_h,
            };
            self.draw_key(
                bmp,
                search_rect,
                submit_label,
                Action::SearchSubmit,
                targets,
            );
        }
    }
}
