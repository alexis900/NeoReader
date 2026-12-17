use crate::app::prelude::*;

impl App {
    pub(crate) fn render_sleep_screen(&self) -> Bitmap {
        let mut bmp = Bitmap::new(PAGE_W as u32, PAGE_H as u32, 255);
        match self.settings.sleep_screen {
            SleepScreen::Current => self.draw_sleep_current(&mut bmp),
            SleepScreen::Minimal => self.draw_sleep_minimal(&mut bmp),
            SleepScreen::Cover => {
                let cover = self
                    .last_read
                    .as_ref()
                    .filter(|path| path.is_file())
                    .and_then(|path| read_book_cover(path).map(|image| (image, file_title(path))));
                if let Some((image, title)) = cover {
                    self.draw_sleep_cover(&mut bmp, &image, &title);
                } else {
                    self.draw_sleep_current(&mut bmp);
                }
            }
        }
        bmp
    }

    fn draw_sleep_current(&self, bmp: &mut Bitmap) {
        let content_w = PAGE_W - 2 * MARGIN;
        icons::draw(bmp, Icon::Moon, MARGIN, 620, 84, 0);
        self.draw_text(bmp, "NeoReader", MARGIN, 800, 64.0, true, 0);
        self.draw_text(bmp, self.t("sleep.hint"), MARGIN, 858, 26.0, false, 0);
        bmp.fill_rect(MARGIN, 920, content_w as u32, 2, 0);
        self.draw_text(
            bmp,
            &self.tf("sleep.footer", &[APP_VERSION]),
            MARGIN,
            970,
            20.0,
            false,
            0,
        );
        self.draw_status_indicators(bmp, PAGE_W - MARGIN, 56);
    }

    pub(crate) fn draw_sleep_cover(&self, bmp: &mut Bitmap, image: &ImageData, title: &str) {
        let content_w = PAGE_W - 2 * MARGIN;
        let frame = Rect {
            x: 268,
            y: 150,
            w: 700,
            h: 900,
        };
        self.draw_frame(bmp, frame, 2, 0);
        let inner = Rect {
            x: frame.x + 4,
            y: frame.y + 4,
            w: frame.w - 8,
            h: frame.h - 8,
        };
        self.draw_image_fit(bmp, image, inner);
        let title = self.truncate_text(title, content_w as f32, 34.0, true);
        self.draw_text_centered(
            bmp,
            &title,
            Rect {
                x: MARGIN,
                y: 1090,
                w: content_w,
                h: 48,
            },
            34.0,
            true,
            0,
        );
        self.draw_text_centered(
            bmp,
            self.t("sleep.hint"),
            Rect {
                x: MARGIN,
                y: 1170,
                w: content_w,
                h: 48,
            },
            26.0,
            false,
            0,
        );
        self.draw_text(
            bmp,
            &self.tf("sleep.footer", &[APP_VERSION]),
            MARGIN,
            1320,
            20.0,
            false,
            0,
        );
        self.draw_status_indicators(bmp, PAGE_W - MARGIN, 56);
    }

    fn draw_sleep_minimal(&self, bmp: &mut Bitmap) {
        let content_w = PAGE_W - 2 * MARGIN;
        icons::draw(bmp, Icon::Moon, (PAGE_W - 72) / 2, 720, 72, 0);
        self.draw_text_centered(
            bmp,
            self.t("sleep.hint"),
            Rect {
                x: MARGIN,
                y: 840,
                w: content_w,
                h: 48,
            },
            26.0,
            false,
            0,
        );
    }
}
