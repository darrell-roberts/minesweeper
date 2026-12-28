//! Shows text with a rainbow animation effect.
use gpui::{
    Animation, AnimationExt, App, ElementId, HighlightStyle, SharedString, StyledText, Window, div,
    hsla, prelude::*,
};
use std::time::Duration;

/// Text with a rainbow that travels across it.
#[derive(IntoElement)]
pub struct RainbowText {
    id: ElementId,
    text: SharedString,
    period: Duration,
}

impl RainbowText {
    /// Create a new [`RainbowText`]
    pub fn new(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            text: text.into(),
            period: Duration::from_secs(3),
        }
    }

    /// Time for one full trip through the color wheel.
    pub fn period(mut self, period: Duration) -> Self {
        self.period = period;
        self
    }
}

impl RenderOnce for RainbowText {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let text = self.text;
        let count = text.chars().count().max(1) as f32;

        div().with_animation(
            self.id,
            Animation::new(self.period).repeat(),
            move |this, delta| {
                let highlights = text
                    .char_indices()
                    .enumerate()
                    .map(|(i, (start, ch))| {
                        // Position picks the base hue; time shifts it.
                        let hue = (i as f32 / count - delta).rem_euclid(1.0);
                        let style = HighlightStyle {
                            color: Some(hsla(hue, 0.9, 0.6, 1.0)),
                            ..Default::default()
                        };
                        // Ranges are byte offsets, not character indices.
                        (start..start + ch.len_utf8(), style)
                    })
                    .collect::<Vec<_>>();

                this.child(StyledText::new(text.clone()).with_highlights(highlights))
            },
        )
    }
}
