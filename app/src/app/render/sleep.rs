use crate::app::prelude::*;

impl App {
    pub(crate) fn render_sleep_screen(&self) -> Bitmap {
        let mut bmp = Bitmap::new(PAGE_W as u32, PAGE_H as u32, 255);
        let content_w = PAGE_W - 2 * MARGIN;
        icons::draw(&mut bmp, Icon::Moon, MARGIN, 620, 84, 0);
        self.draw_text(&mut bmp, "NeoReader", MARGIN, 800, 64.0, true, 0);
        self.draw_text(&mut bmp, self.t("sleep.hint"), MARGIN, 858, 26.0, false, 0);
        bmp.fill_rect(MARGIN, 920, content_w as u32, 2, 0);
        self.draw_text(
            &mut bmp,
            &self.tf("sleep.footer", &[APP_VERSION]),
            MARGIN,
            970,
            20.0,
            false,
            0,
        );
        self.draw_status_indicators(&mut bmp, PAGE_W - MARGIN, 56, false);
        bmp
    }
}
