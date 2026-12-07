use std::fmt;

use crossterm::event::{Event, KeyCode, KeyEventKind, KeyModifiers};
use ratatui::{
    Frame,
    style::{Modifier, Style},
    text::Line,
    widgets::{Block, Borders, List, ListItem, ListState, Paragraph},
};
use xai_grok_shell::agent::ProviderStatus;

use crate::app::{actions::Action, app_view::InputOutcome};

#[derive(Default)]
pub struct ProviderKey(pub(crate) String);

impl fmt::Debug for ProviderKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[redacted]")
    }
}

pub struct ProviderDialog {
    rows: Vec<ProviderStatus>,
    selected: usize,
    key: Option<ProviderKey>,
    saving: bool,
    error: Option<&'static str>,
}

impl ProviderDialog {
    pub fn open() -> Result<Self, &'static str> {
        let rows = xai_grok_shell::agent::provider_statuses()?;
        Ok(Self {
            rows,
            selected: 0,
            key: None,
            saving: false,
            error: None,
        })
    }

    pub fn take_submission(&mut self) -> Option<(String, ProviderKey)> {
        let key = self.key.take()?;
        let provider = self.rows.get(self.selected)?;
        self.saving = true;
        Some((provider.id.clone(), key))
    }

    pub fn save_failed(&mut self, msg: &'static str) {
        self.saving = false;
        self.key = Some(ProviderKey::default());
        self.error = Some(msg);
    }

    pub fn input(&mut self, event: &Event) -> InputOutcome {
        if self.saving {
            return InputOutcome::Unchanged;
        }
        if let Event::Paste(text) = event {
            if let Some(key) = &mut self.key {
                let text = text.trim();
                if text.chars().any(char::is_control) {
                    self.error = Some("Paste one API key on a single line");
                } else {
                    key.0.push_str(text);
                    self.error = None;
                }
            }
            return InputOutcome::Changed;
        }
        let Event::Key(k) = event else {
            return InputOutcome::Changed;
        };
        if k.kind == KeyEventKind::Release {
            return InputOutcome::Unchanged;
        }
        if k.code == KeyCode::Esc
            || (k.code == KeyCode::Char('c') && k.modifiers.contains(KeyModifiers::CONTROL))
        {
            return InputOutcome::Action(Action::CloseProviders);
        }
        if let Some(key) = &mut self.key {
            match k.code {
                KeyCode::Enter if !key.0.trim().is_empty() => {
                    return InputOutcome::Action(Action::SaveProviderKey);
                }
                KeyCode::Backspace => {
                    key.0.pop();
                }
                KeyCode::Char('u') if k.modifiers.contains(KeyModifiers::CONTROL) => key.0.clear(),
                KeyCode::Char(ch)
                    if (k.modifiers - KeyModifiers::SHIFT).is_empty() && !ch.is_control() =>
                {
                    key.0.push(ch)
                }
                _ => return InputOutcome::Unchanged,
            }
            self.error = None;
        } else {
            match k.code {
                KeyCode::Up => self.selected = self.selected.saturating_sub(1),
                KeyCode::Down => {
                    self.selected = (self.selected + 1).min(self.rows.len().saturating_sub(1))
                }
                KeyCode::Home => self.selected = 0,
                KeyCode::End => self.selected = self.rows.len().saturating_sub(1),
                KeyCode::Enter if !self.rows.is_empty() => self.key = Some(ProviderKey::default()),
                _ => return InputOutcome::Unchanged,
            }
        }
        InputOutcome::Changed
    }

    pub fn draw(&self, frame: &mut Frame) {
        let area = frame.area();
        let block = Block::default()
            .title(" Model providers ")
            .borders(Borders::ALL);
        let inner = block.inner(area);
        frame.render_widget(block, area);
        if self.saving {
            frame.render_widget(Paragraph::new("Saving API key…"), inner);
        } else if let Some(key) = &self.key {
            let row = &self.rows[self.selected];
            let lines = vec![
                Line::from(row.id.as_str()),
                Line::from(row.base_url.as_str()),
                Line::from(format!("Environment: {}", row.env_keys.join(", "))),
                Line::from(""),
                Line::from(format!(
                    "API key: {}",
                    "•".repeat(key.0.chars().count().min(48))
                )),
                Line::from(self.error.unwrap_or("Enter to save · Esc to cancel")),
            ];
            frame.render_widget(Paragraph::new(lines), inner);
        } else {
            let list = List::new(self.rows.iter().map(|r| {
                ListItem::new(format!(
                    "{}   {}",
                    r.id,
                    r.source.as_deref().unwrap_or("Not configured")
                ))
            }))
            .highlight_symbol("› ")
            .highlight_style(Style::default().add_modifier(Modifier::REVERSED))
            .block(Block::default().title("↑/↓ select · Enter to set API key · Esc to close"));
            frame.render_stateful_widget(
                list,
                inner,
                &mut ListState::default().with_selected(Some(self.selected)),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::KeyEvent;
    use ratatui::{Terminal, backend::TestBackend};

    #[test]
    fn key_entry_masks_pastes_and_only_submits_on_enter() {
        let mut dialog = ProviderDialog {
            rows: vec![ProviderStatus {
                id: "stepfun".into(),
                base_url: "https://co.air-outer.com/v1".into(),
                env_keys: vec!["STEPFUN_API_KEY".into()],
                source: None,
            }],
            selected: 0,
            key: None,
            saving: false,
            error: None,
        };
        let enter = Event::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        dialog.input(&enter);
        dialog.input(&Event::Paste("first\nsecond".into()));
        assert!(dialog.error.is_some());
        dialog.input(&Event::Paste("unit-test-token".into()));
        let mut terminal = Terminal::new(TestBackend::new(80, 12)).unwrap();
        terminal.draw(|f| dialog.draw(f)).unwrap();
        let screen: String = terminal
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect();
        assert!(screen.contains("••••"));
        assert!(!screen.contains("unit-test-token"));
        assert!(matches!(
            dialog.input(&enter),
            InputOutcome::Action(Action::SaveProviderKey)
        ));
        let (id, key) = dialog.take_submission().unwrap();
        assert_eq!(id, "stepfun");
        assert_eq!(key.0, "unit-test-token");
        assert_eq!(format!("{key:?}"), "[redacted]");
        assert!(dialog.take_submission().is_none());
    }
}
