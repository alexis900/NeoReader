use crate::app::prelude::*;

mod library;
mod notes;
mod reader;
mod reading;
mod settings;
mod wifi;

impl App {
    pub fn tap(&mut self, x: i32, y: i32) -> bool {
        if self.suppress_tap {
            self.suppress_tap = false;
            let drag = self.scroll_drag.take();
            if let Some(drag) = drag {
                let target = (drag.start_offset - (y - drag.start_y)).clamp(0, self.scroll_max);
                if target != self.scroll_y {
                    self.scroll_y = target;
                    self.force_full_next = true;
                    self.partial_next = false;
                    return true;
                }
            }
            return false;
        }
        self.scroll_drag = None;
        if self.highlight_mode && self.reader.is_some() {
            if let Some(range) = self.current_selection_range() {
                self.selection_drag = None;
                self.selection_preview = None;
                return self.add_text_highlight(range);
            }
            if let Some((block_index, cursor)) = self.text_cursor_at(x, y) {
                if let Some(range) = self.snapped_range(block_index, cursor, cursor) {
                    self.selection_drag = None;
                    self.selection_preview = None;
                    return self.add_text_highlight(range);
                }
            }
        }
        let Some(target) = self
            .hit_targets
            .iter()
            .rev()
            .find(|target| target.rect.contains(x, y))
            .cloned()
        else {
            return false;
        };
        self.dispatch_action(target.action)
    }

    pub(crate) fn dispatch_action(&mut self, action: Action) -> bool {
        match action {
            Action::OpenPath(..)
            | Action::OpenLibrary
            | Action::OpenEntry(..)
            | Action::CycleLibrarySort
            | Action::ToggleLibraryView
            | Action::OpenLibraryFilter
            | Action::CloseLibraryFilter
            | Action::HomeCarouselPrev
            | Action::HomeCarouselNext
            | Action::BackHome
            | Action::BackLibrary
            | Action::RescanLibrary => self.tap_library(action),
            Action::OpenSettings
            | Action::ToggleAutostart
            | Action::ToggleNightMode
            | Action::SetSshMode(..)
            | Action::CycleSshMode
            | Action::SelectSettingsSection(..)
            | Action::OpenSubpage(..)
            | Action::BackToRoot
            | Action::SetLightLevel(..)
            | Action::CycleSleepTimeout
            | Action::SleepNow
            | Action::ToggleTouchZones
            | Action::RefreshDiagnostics
            | Action::ToggleLanguage
            | Action::CycleRefreshMode
            | Action::CycleReadingProfile
            | Action::FontDown
            | Action::FontUp
            | Action::MarginDown
            | Action::MarginUp
            | Action::MarginTopDown
            | Action::MarginTopUp
            | Action::MarginBottomDown
            | Action::MarginBottomUp
            | Action::LineHeightDown
            | Action::LineHeightUp
            | Action::SelectReadingProfile(..)
            | Action::SelectFontFamily(..)
            | Action::ToggleJustifyText
            | Action::CycleParagraphIndent
            | Action::CycleParagraphGap
            | Action::CycleFullRefreshEvery
            | Action::ToggleReaderHeader
            | Action::ToggleReaderFooter
            | Action::ToggleReaderProgress
            | Action::ToggleStatusIndicators
            | Action::ToggleClock
            | Action::ToggleClock24h
            | Action::ToggleClockManual
            | Action::ClockHourDown
            | Action::ClockHourUp
            | Action::ClockMinuteDown
            | Action::ClockMinuteUp
            | Action::CycleSleepScreen
            | Action::ResetSettings
            | Action::ClearReadingData
            | Action::ClearCoverCache
            | Action::ConfirmPending
            | Action::CancelPending
            | Action::ExitToKindle => self.tap_settings(action),
            Action::ToggleWifi
            | Action::ToggleAirplaneMode
            | Action::RefreshWifi
            | Action::OpenWifiNetworks
            | Action::ScanWifi
            | Action::SelectWifiNetwork(..)
            | Action::ForgetWifiNetwork(..)
            | Action::WifiPagePrev
            | Action::WifiPageNext
            | Action::BackToWifi
            | Action::BackToWifiNetworks => self.tap_wifi(action),
            Action::OpenToc
            | Action::CloseToc
            | Action::GotoTocEntry(..)
            | Action::TocPagePrev
            | Action::TocPageNext
            | Action::OpenSearch
            | Action::CloseSearch
            | Action::SearchKey(..)
            | Action::SearchBackspace
            | Action::SearchClear
            | Action::GotoSearchHit { .. }
            | Action::SetKeyboardLayout(..)
            | Action::ToggleKeyboardShift
            | Action::ToggleKeyboardSymbols
            | Action::SearchSubmit
            | Action::ToggleBookmark
            | Action::OpenBookmarks
            | Action::CloseBookmarks
            | Action::GotoBookmark(..)
            | Action::RemoveBookmark(..)
            | Action::BookmarksPagePrev
            | Action::BookmarksPageNext => self.tap_reader(action),
            Action::OpenNotes
            | Action::CloseNotes
            | Action::GotoHighlight(..)
            | Action::RemoveHighlight(..)
            | Action::EditHighlightNote(..)
            | Action::CancelNoteEdit
            | Action::NotesPagePrev
            | Action::NotesPageNext => self.tap_notes(action),
            Action::JumpPercent(..)
            | Action::ToggleHighlightMode
            | Action::OpenQuickSettings
            | Action::CloseQuickSettings
            | Action::PrevPage
            | Action::NextPage => self.tap_reading(action),
        }
    }

    /// Update an active slider or text selection while a finger is dragged.
    pub fn drag(&mut self, x: i32, y: i32) -> bool {
        let is_slider = self
            .hit_targets
            .iter()
            .rev()
            .find(|target| target.rect.contains(x, y))
            .is_some_and(|target| matches!(target.action, Action::SetLightLevel(_)));
        if is_slider {
            return self.tap(x, y);
        }
        if self.highlight_mode {
            let Some((block_index, cursor)) = self.text_cursor_at(x, y) else {
                return false;
            };
            if let Some(drag) = self.selection_drag.as_mut() {
                if drag.block_index != block_index || drag.focus == cursor {
                    return false;
                }
                drag.focus = cursor;
            } else {
                self.selection_drag = Some(SelectionDrag {
                    block_index,
                    anchor: cursor,
                    focus: cursor,
                });
            }
            self.selection_preview = self.current_selection_range();
            self.partial_next = true;
            return true;
        }
        if self.scroll_max <= 0 {
            return false;
        }
        let Some(drag) = self.scroll_drag else {
            self.scroll_drag = Some(ScrollDrag {
                start_y: y,
                start_offset: self.scroll_y,
            });
            return false;
        };
        if (y - drag.start_y).abs() < 16 {
            return false;
        }
        self.suppress_tap = true;
        false
    }
}
