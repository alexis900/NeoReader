use crate::app::prelude::*;

impl App {
    pub(crate) fn toc_total_pages(&self) -> usize {
        self.reader
            .as_ref()
            .map(|reader| reader.book.toc.len().div_ceil(TOC_PER_PAGE).max(1))
            .unwrap_or(1)
    }

    pub(crate) fn bookmark_total_pages(&self) -> usize {
        self.reader
            .as_ref()
            .map(|reader| {
                let key = reader.path.to_string_lossy().to_string();
                self.bookmarks
                    .get(&key)
                    .map(|list| list.len().div_ceil(BOOKMARKS_PER_PAGE).max(1))
                    .unwrap_or(1)
            })
            .unwrap_or(1)
    }

    pub(crate) fn current_bookmark(&self) -> Option<BookmarkPosition> {
        let reader = self.reader.as_ref()?;
        let (block_index, char_index) = reader.document.first_position_on_page(reader.page)?;
        Some(BookmarkPosition {
            block_index,
            char_index,
        })
    }

    pub(crate) fn current_page_is_bookmarked(&self) -> bool {
        let Some(reader) = self.reader.as_ref() else {
            return false;
        };
        let Some(position) = self.current_bookmark() else {
            return false;
        };
        let key = reader.path.to_string_lossy().to_string();
        self.bookmarks
            .get(&key)
            .is_some_and(|list| list.contains(&position))
    }

    pub(crate) fn highlight_text(&self, highlight: &TextHighlight) -> String {
        let Some(reader) = self.reader.as_ref() else {
            return String::new();
        };
        let Some(block) = reader.book.blocks.get(highlight.block_index) else {
            return String::new();
        };
        let chars: Vec<char> = block.text.chars().collect();
        let start = highlight.char_start.min(chars.len());
        let end = highlight.char_end.min(chars.len()).max(start);
        let mut text: String = chars[start..end].iter().collect();
        text = text.replace('\n', " ");
        text.trim().to_string()
    }

    pub(crate) fn notes_total_pages(&self) -> usize {
        self.reader
            .as_ref()
            .map(|reader| {
                let key = reader.path.to_string_lossy().to_string();
                self.highlights
                    .get(&key)
                    .map(|list| list.len().div_ceil(NOTES_PER_PAGE).max(1))
                    .unwrap_or(1)
            })
            .unwrap_or(1)
    }

    pub(crate) fn text_cursor_at(&self, x: i32, y: i32) -> Option<(usize, usize)> {
        let reader = self.reader.as_ref()?;
        let page = reader.document.pages.get(reader.page.saturating_sub(1))?;
        let config = &reader.document.config;
        let local_y = y as f32 - config.margin_top;
        let mut best_line = None;
        let mut best_distance = f32::MAX;
        for line in &page.lines {
            if line.glyphs.is_empty() || line.block_index >= reader.book.blocks.len() {
                continue;
            }
            let distance = (local_y - line.baseline).abs();
            if distance <= line.font_size * 0.95 && distance < best_distance {
                best_distance = distance;
                best_line = Some(line);
            }
        }
        let line = best_line?;
        let local_x = x as f32 - config.margin_left;
        if local_x < -20.0 || local_x > config.content_width() + 20.0 {
            return None;
        }
        let mut boundary = line.glyphs[0].source_index;
        for (index, glyph) in line.glyphs.iter().enumerate() {
            let approx = line.font_size * 0.55;
            let width = match line.glyphs.get(index + 1) {
                Some(next) if next.x - glyph.x < line.font_size * 1.3 && next.x > glyph.x => {
                    next.x - glyph.x
                }
                _ => approx,
            };
            if local_x < glyph.x - 1.0 || local_x < glyph.x + width * 0.5 {
                boundary = glyph.source_index;
                break;
            }
            boundary = glyph.source_index + 1;
            if local_x <= glyph.x + width + 1.0 {
                break;
            }
        }
        Some((line.block_index, boundary))
    }

    pub(crate) fn snapped_range(
        &self,
        block_index: usize,
        anchor: usize,
        focus: usize,
    ) -> Option<HighlightRange> {
        let reader = self.reader.as_ref()?;
        let text = &reader.book.blocks.get(block_index)?.text;
        let chars: Vec<char> = text.chars().collect();
        if chars.is_empty() {
            return None;
        }
        let (mut start, mut end) = if anchor <= focus {
            (anchor.min(chars.len()), focus.min(chars.len()))
        } else {
            (focus.min(chars.len()), anchor.min(chars.len()))
        };
        if start == end {
            if start < chars.len() {
                end = start + 1;
            } else if start > 0 {
                start -= 1;
            } else {
                return None;
            }
        }
        while start < end && chars[start].is_whitespace() {
            start += 1;
        }
        while end > start && chars[end - 1].is_whitespace() {
            end -= 1;
        }
        if start >= end {
            return None;
        }
        while start > 0 && !chars[start - 1].is_whitespace() {
            start -= 1;
        }
        while end < chars.len() && !chars[end].is_whitespace() {
            end += 1;
        }
        Some(HighlightRange {
            block_index,
            char_start: start,
            char_end: end,
        })
    }

    pub(crate) fn current_selection_range(&self) -> Option<HighlightRange> {
        let drag = self.selection_drag?;
        self.snapped_range(drag.block_index, drag.anchor, drag.focus)
    }

    pub(crate) fn add_text_highlight(&mut self, range: HighlightRange) -> bool {
        let Some(reader) = self.reader.as_ref() else {
            return false;
        };
        let key = reader.path.to_string_lossy().to_string();
        let list = self.highlights.entry(key).or_default();
        let highlight = TextHighlight {
            block_index: range.block_index,
            char_start: range.char_start,
            char_end: range.char_end,
            note: String::new(),
        };
        if list.contains(&highlight) {
            return false;
        }
        list.push(highlight);
        list.sort_by_key(|item| (item.block_index, item.char_start, item.char_end));
        let _ = self.save_highlights();
        true
    }

    pub(crate) fn cover_for(&mut self, path: &Path) -> Option<Rc<ImageData>> {
        if let Some(cached) = self.cover_cache.get(path) {
            return cached.clone();
        }
        let cover = read_book_cover(path).map(Rc::new);
        self.cover_cache.insert(path.to_path_buf(), cover.clone());
        cover
    }

    pub(crate) fn library_visible_indices(&self) -> Vec<usize> {
        let filter = self.library_filter.trim().to_lowercase();
        let mut indices: Vec<usize> = self
            .entries
            .iter()
            .enumerate()
            .filter(|(_, entry)| {
                if filter.is_empty() {
                    return true;
                }
                entry.title.to_lowercase().contains(&filter)
                    || entry
                        .author
                        .as_deref()
                        .unwrap_or("")
                        .to_lowercase()
                        .contains(&filter)
                    || entry.format.to_lowercase().contains(&filter)
            })
            .map(|(index, _)| index)
            .collect();
        let entries = &self.entries;
        let progress = &self.progress;
        match self.settings.library_sort {
            LibrarySort::Title => indices.sort_by(|a, b| {
                entries[*a]
                    .title
                    .to_lowercase()
                    .cmp(&entries[*b].title.to_lowercase())
                    .then_with(|| entries[*a].path.cmp(&entries[*b].path))
            }),
            LibrarySort::Author => indices.sort_by(|a, b| {
                entries[*a]
                    .author
                    .as_deref()
                    .unwrap_or("")
                    .to_lowercase()
                    .cmp(&entries[*b].author.as_deref().unwrap_or("").to_lowercase())
                    .then_with(|| {
                        entries[*a]
                            .title
                            .to_lowercase()
                            .cmp(&entries[*b].title.to_lowercase())
                    })
            }),
            LibrarySort::Progress => indices.sort_by(|a, b| {
                let pa = progress
                    .get(&entries[*a].path.to_string_lossy().to_string())
                    .map(|record| percent(record.page, record.total_pages))
                    .unwrap_or(0);
                let pb = progress
                    .get(&entries[*b].path.to_string_lossy().to_string())
                    .map(|record| percent(record.page, record.total_pages))
                    .unwrap_or(0);
                pb.cmp(&pa).then_with(|| {
                    entries[*a]
                        .title
                        .to_lowercase()
                        .cmp(&entries[*b].title.to_lowercase())
                })
            }),
            LibrarySort::Date => indices.sort_by(|a, b| {
                entries[*b]
                    .modified
                    .cmp(&entries[*a].modified)
                    .then_with(|| {
                        entries[*a]
                            .title
                            .to_lowercase()
                            .cmp(&entries[*b].title.to_lowercase())
                    })
            }),
        }
        indices
    }

    pub(crate) fn draw_image_fit(&self, bitmap: &mut Bitmap, image: &ImageData, target: Rect) {
        if image.width == 0
            || image.height == 0
            || image.gray.len() < image.width as usize * image.height as usize
            || target.w <= 0
            || target.h <= 0
        {
            return;
        }
        let scale =
            (target.w as f32 / image.width as f32).min(target.h as f32 / image.height as f32);
        let draw_w = ((image.width as f32 * scale).round() as u32).max(1);
        let draw_h = ((image.height as f32 * scale).round() as u32).max(1);
        let offset_x = target.x + (target.w - draw_w as i32) / 2;
        let offset_y = target.y + (target.h - draw_h as i32) / 2;
        for y in 0..draw_h {
            let sy = ((y as u64 * image.height as u64) / draw_h as u64) as usize;
            let py = offset_y + y as i32;
            if py < 0 || py >= bitmap.height as i32 {
                continue;
            }
            for x in 0..draw_w {
                let sx = ((x as u64 * image.width as u64) / draw_w as u64) as usize;
                let px = offset_x + x as i32;
                if px < 0 || px >= bitmap.width as i32 {
                    continue;
                }
                bitmap.pixels[py as usize * bitmap.width as usize + px as usize] =
                    image.gray[sy * image.width as usize + sx];
            }
        }
    }

    pub(crate) fn draw_cover_art(
        &self,
        bitmap: &mut Bitmap,
        rect: Rect,
        title: &str,
        format: &str,
        cover: Option<&ImageData>,
    ) {
        self.draw_frame(bitmap, rect, 2, 0);
        if let Some(image) = cover {
            let inner = Rect {
                x: rect.x + 4,
                y: rect.y + 4,
                w: (rect.w - 8).max(1),
                h: (rect.h - 8).max(1),
            };
            self.draw_image_fit(bitmap, image, inner);
            return;
        }
        let large = rect.w >= 180;
        let lomo_w = if large { 12 } else { 10 };
        let content_x = rect.x + if large { 12 } else { 10 };
        bitmap.fill_rect(content_x, rect.y + 2, lomo_w as u32, (rect.h - 4) as u32, 0);
        let icon_size = if large { 36 } else { 28 };
        let icon_x = rect.x + if large { 38 } else { 30 };
        let icon_y = rect.y + if large { 14 } else { 12 };
        icons::draw(bitmap, Icon::File, icon_x, icon_y, icon_size, 0);
        let text_x = rect.x + if large { 38 } else { 30 };
        let text_w = (rect.w - if large { 64 } else { 46 }) as f32;
        let font_size = if large { 20.0 } else { 18.0 };
        let max_lines = if large { 4 } else { 3 };
        let start_y = rect.y + if large { 80 } else { 64 };
        let step = if large { 26 } else { 24 };
        let cover_lines = self.wrap_text_lines(title, text_w, font_size, true, max_lines);
        for (line_index, line) in cover_lines.iter().enumerate() {
            self.draw_text(
                bitmap,
                line,
                text_x,
                start_y + line_index as i32 * step,
                font_size,
                true,
                0,
            );
        }
        let format = self.truncate_text(format, text_w, 18.0, true);
        self.draw_text(
            bitmap,
            &format,
            text_x,
            rect.y + rect.h - if large { 16 } else { 14 },
            18.0,
            true,
            0,
        );
    }

    pub(crate) fn save_bookmarks(&self) -> std::io::Result<()> {
        fs::create_dir_all(&self.config.data_dir)?;
        let mut entries: Vec<_> = self.bookmarks.iter().collect();
        entries.sort_by(|a, b| a.0.cmp(b.0));
        let mut out = String::new();
        for (path, list) in entries {
            let mut sorted = list.clone();
            sorted.sort();
            sorted.dedup();
            for bookmark in sorted {
                out.push_str(&format!(
                    "{}\t{}\t{}\n",
                    path, bookmark.block_index, bookmark.char_index
                ));
            }
        }
        platform::atomic::write_atomic(&self.config.data_dir.join("bookmarks.tsv"), out.as_bytes())
    }

    pub(crate) fn save_highlights(&self) -> std::io::Result<()> {
        fs::create_dir_all(&self.config.data_dir)?;
        let mut entries: Vec<_> = self.highlights.iter().collect();
        entries.sort_by(|a, b| a.0.cmp(b.0));
        let mut out = String::new();
        for (path, list) in entries {
            let mut sorted = list.clone();
            sorted.sort_by_key(|h| (h.block_index, h.char_start, h.char_end));
            for highlight in sorted {
                let note = highlight.note.replace(['\t', '\n', '\r'], " ");
                out.push_str(&format!(
                    "{}\t{}\t{}\t{}\t{}\n",
                    path, highlight.block_index, highlight.char_start, highlight.char_end, note
                ));
            }
        }
        platform::atomic::write_atomic(&self.config.data_dir.join("highlights.tsv"), out.as_bytes())
    }

    pub(crate) fn save_state(&self) -> std::io::Result<()> {
        fs::create_dir_all(&self.config.data_dir)?;
        let mut entries: Vec<_> = self.progress.iter().collect();
        entries.sort_by(|a, b| a.0.cmp(b.0));
        let mut out = String::new();
        for (path, record) in entries {
            out.push_str(&format!(
                "{}\t{}\t{}\n",
                path, record.page, record.total_pages
            ));
        }
        platform::atomic::write_atomic(&self.config.data_dir.join("progress.tsv"), out.as_bytes())?;
        if let Some(last) = &self.last_read {
            platform::atomic::write_atomic(
                &self.config.data_dir.join("last_read.txt"),
                last.to_string_lossy().as_bytes(),
            )?;
        }
        Ok(())
    }

    pub(crate) fn save_settings(&self) -> std::io::Result<()> {
        fs::create_dir_all(&self.config.data_dir)?;
        let out = format!(
            "autostart\t{}\nnight_mode\t{}\nssh_mode\t{}\nssh_server\t{}\nsleep_timeout\t{}\ntouch_zones\t{}\nlanguage\t{}\nfont_size\t{:.1}\nmargin\t{:.1}\nmargin_top\t{:.1}\nmargin_bottom\t{:.1}\nline_height\t{:.2}\nkeyboard_layout\t{}\nrefresh_mode\t{}\nfull_refresh_every\t{}\nreading_profile\t{}\nfont_family\t{}\njustify_text\t{}\nparagraph_indent\t{:.1}\nparagraph_gap\t{:.2}\nlibrary_sort\t{}\nlibrary_view\t{}\nshow_reader_header\t{}\nshow_reader_footer\t{}\nshow_reader_progress\t{}\nshow_status_indicators\t{}\nshow_clock\t{}\nclock_24h\t{}\nclock_manual_enabled\t{}\nclock_manual_hour\t{}\nclock_manual_minute\t{}\nclock_manual_epoch\t{}\nsleep_screen\t{}\n",
            bool_flag(self.settings.autostart),
            bool_flag(self.settings.night_mode),
            self.settings.ssh_mode.code(),
            bool_flag(self.settings.ssh_mode == SshMode::AllowNoPassword),
            self.settings.sleep_timeout_minutes,
            if self.settings.invert_touch_zones {
                "inverted"
            } else {
                "standard"
            },
            self.settings.language.code(),
            self.settings.font_size,
            self.settings.margin,
            self.settings.margin_top,
            self.settings.margin_bottom,
            self.settings.line_height,
            self.settings.keyboard_layout.code(),
            self.settings.refresh_mode.code(),
            self.settings.full_refresh_every,
            self.settings.reading_profile.code(),
            font_family_code(self.settings.font_family),
            bool_flag(self.settings.justify_text),
            self.settings.paragraph_indent,
            self.settings.paragraph_gap,
            self.settings.library_sort.code(),
            self.settings.library_view.code(),
            bool_flag(self.settings.show_reader_header),
            bool_flag(self.settings.show_reader_footer),
            bool_flag(self.settings.show_reader_progress),
            bool_flag(self.settings.show_status_indicators),
            bool_flag(self.settings.show_clock),
            bool_flag(self.settings.clock_24h),
            bool_flag(self.settings.clock_manual_enabled),
            self.settings.clock_manual_hour,
            self.settings.clock_manual_minute,
            self.settings.clock_manual_epoch,
            self.settings.sleep_screen.code()
        );
        platform::atomic::write_atomic(&self.config.data_dir.join("settings.tsv"), out.as_bytes())
    }
}
