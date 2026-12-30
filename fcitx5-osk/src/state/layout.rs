use std::{mem, rc::Rc};

use iced::{
    Element, Font, Padding, Size,
    alignment::Horizontal,
    widget::{Column, Container},
};

use crate::{
    app::Message,
    config::QuickActionBarState,
    layout::{
        ExpandedCandidateLayout, ImPickerLayout, KLength, KeyAreaLayout, SettingLayout,
        ToElementCommonParams, ToolbarLayout,
    },
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ActivePanel {
    #[default]
    Keyboard,
    Settings,
    ImPicker,
    CandidateExpanded,
}

pub struct LayoutState {
    size: (KLength, KLength),
    scale_factor: f32,
    unit: KLength,
    padding: Padding,
    toolbar_gap: f32,
    outer_padding_override: Option<f32>,
    row_spacing_override: Option<f32>,
    toolbar_layout: ToolbarLayout,
    candidate_font: Font,
    key_area_layout: Rc<KeyAreaLayout>,
    setting_layout: SettingLayout,
    im_picker_layout: ImPickerLayout,
    expanded_candidate_layout: ExpandedCandidateLayout,
    active_panel: ActivePanel,
    width: KLength,
}

impl LayoutState {
    pub fn new(
        width: KLength,
        key_area_layout: Rc<KeyAreaLayout>,
        quick_action_bar_state: QuickActionBarState,
    ) -> Self {
        let mut res = Self {
            size: Default::default(),
            scale_factor: 1.0,
            unit: Default::default(),
            padding: Default::default(),
            toolbar_gap: 6.0,
            outer_padding_override: None,
            row_spacing_override: None,
            toolbar_layout: ToolbarLayout::new(
                key_area_layout.min_toolbar_height_u(),
                quick_action_bar_state,
            ),
            candidate_font: Default::default(),
            key_area_layout,
            setting_layout: SettingLayout,
            im_picker_layout: ImPickerLayout,
            expanded_candidate_layout: ExpandedCandidateLayout,
            active_panel: ActivePanel::Keyboard,
            width,
        };
        res.calculate_size();
        res
    }

    fn outer_padding_px(&self) -> f32 {
        match self.outer_padding_override {
            Some(p) => p.clamp(0.0, 24.0),
            None => {
                let width_u = self.key_area_layout.width_u().max(1) as f32;
                (self.width.val() / (width_u + 3.0) * 1.5).clamp(10.0, 14.0)
            }
        }
    }

    fn calculate_size(&mut self) {
        // because of scaling issue, the actual window size is different from the one calculated in
        // this method.
        let outer_pad = self.outer_padding_px();
        let width_u = self.key_area_layout.width_u().max(1) as f32;
        let inner_width = (self.width.val() - 2.0 * outer_pad).max(width_u);
        let unit = KLength::from(inner_width / width_u);
        let key_area_size = self
            .key_area_layout
            .size_with_row_spacing(unit, self.row_spacing_override);
        let toolbar_gap = self.row_spacing_override.unwrap_or(unit.val());

        self.unit = unit;
        self.toolbar_gap = toolbar_gap;
        let width = key_area_size.0 + KLength::from(2.0 * outer_pad);
        let height = key_area_size.1
            + self.toolbar_layout.height_u() * unit
            + KLength::from(2.0 * outer_pad + toolbar_gap);
        self.size = (width, height);
        self.padding = Padding::from([outer_pad, outer_pad]);
        tracing::debug!(
            "unit: {}, keyboard size: {:?}, key area size: {:?}, padding: {:?}",
            self.unit,
            self.size,
            key_area_size,
            self.padding
        );
    }

    pub fn update_theme_metrics(
        &mut self,
        keyboard_padding: Option<f32>,
        row_spacing: Option<f32>,
    ) -> bool {
        if self.outer_padding_override == keyboard_padding
            && self.row_spacing_override == row_spacing
        {
            return false;
        }
        let old_size = self.size();
        self.outer_padding_override = keyboard_padding;
        self.row_spacing_override = row_spacing;
        self.calculate_size();
        old_size != self.size()
    }

    pub fn available_candidate_width(&self) -> KLength {
        // minus outer padding on both sides
        self.size.0 - KLength::from(2.0 * self.padding.left)
    }

    pub fn size(&self) -> Size<KLength> {
        Size::from(self.size)
    }

    pub fn unit(&self) -> KLength {
        self.unit
    }

    pub fn font_size(&self) -> KLength {
        self.unit * self.key_area_layout.primary_text_size_u()
    }

    pub fn update_width(&mut self, width: KLength) {
        self.width = width;
        self.calculate_size();
    }

    pub fn update_scale_factor(&mut self, mut scale_factor: f32) -> f32 {
        mem::swap(&mut self.scale_factor, &mut scale_factor);
        self.calculate_size();
        scale_factor
    }

    pub fn update_key_area_layout(
        &mut self,
        mut width: KLength,
        mut key_area_layout: Rc<KeyAreaLayout>,
    ) -> Rc<KeyAreaLayout> {
        let new_min_toolbar_height_u = key_area_layout.min_toolbar_height_u();
        mem::swap(&mut self.key_area_layout, &mut key_area_layout);
        mem::swap(&mut self.width, &mut width);
        self.toolbar_layout
            .update_height_u(new_min_toolbar_height_u);
        self.calculate_size();
        key_area_layout
    }

    pub fn update_candidate_font(&mut self, font: Font) {
        self.candidate_font = font;
    }

    pub fn active_panel(&self) -> ActivePanel {
        self.active_panel
    }

    pub fn close_sub_panel(&mut self) {
        self.active_panel = ActivePanel::Keyboard;
    }

    pub fn is_setting_shown(&self) -> bool {
        self.active_panel == ActivePanel::Settings
    }

    pub fn update_quick_action_bar_state(
        &mut self,
        quick_action_bar_state: QuickActionBarState,
    ) -> bool {
        self.toolbar_layout
            .update_quick_action_bar_state(quick_action_bar_state)
    }

    pub fn to_element<'a, 'b>(
        &'a self,
        params: &'a ToElementCommonParams<'b>,
    ) -> Element<'b, Message> {
        let size = self.size();
        let key_area_height = self
            .key_area_layout
            .size_with_row_spacing(self.unit, self.row_spacing_override)
            .1;
        let mut keyboard = Column::new()
            .align_x(Horizontal::Center)
            .width(size.width)
            .height(size.height)
            .padding(self.padding)
            .spacing(self.toolbar_gap)
            .push(self.toolbar_layout.to_element(
                params,
                self.unit,
                self.candidate_font,
                self.key_area_layout.primary_text_size_u(),
            ));

        keyboard = match self.active_panel {
            ActivePanel::Settings => keyboard.push(
                Container::new(self.setting_layout.to_element(
                    params,
                    self.unit,
                    self.key_area_layout.primary_text_size_u(),
                ))
                .height(key_area_height),
            ),
            ActivePanel::ImPicker => keyboard.push(
                Container::new(self.im_picker_layout.to_element(
                    params,
                    self.unit,
                    self.key_area_layout.primary_text_size_u(),
                ))
                .height(key_area_height),
            ),
            ActivePanel::CandidateExpanded
                if params.state.im().candidate_area_state().has_candidate() =>
            {
                keyboard.push(
                    Container::new(self.expanded_candidate_layout.to_element(
                        params,
                        self.unit,
                        self.candidate_font,
                        self.key_area_layout.primary_text_size_u(),
                    ))
                    .height(key_area_height),
                )
            }
            _ => keyboard.push(self.key_area_layout.to_element_with_row_spacing(
                self.unit,
                self.row_spacing_override,
                params.state,
            )),
        };
        keyboard.into()
    }

    /// Return if layout is changed
    pub fn on_event(&mut self, event: LayoutEvent) -> bool {
        let mut changed = false;
        match event {
            LayoutEvent::ToggleSetting => {
                self.active_panel = if self.active_panel == ActivePanel::Settings {
                    ActivePanel::Keyboard
                } else {
                    ActivePanel::Settings
                };
            }
            LayoutEvent::ToggleImPicker => {
                self.active_panel = if self.active_panel == ActivePanel::ImPicker {
                    ActivePanel::Keyboard
                } else {
                    ActivePanel::ImPicker
                };
            }
            LayoutEvent::ToggleCandidateExpanded => {
                self.active_panel = if self.active_panel == ActivePanel::CandidateExpanded {
                    ActivePanel::Keyboard
                } else {
                    ActivePanel::CandidateExpanded
                };
            }
            LayoutEvent::CloseSubPanel => {
                self.active_panel = ActivePanel::Keyboard;
            }
            LayoutEvent::SyncLayout(_) => {}
            LayoutEvent::UpdateQuickActionBarState(quick_action_bar_state) => {
                changed = self.update_quick_action_bar_state(quick_action_bar_state);
            }
            LayoutEvent::ToggleQuickActionBar => {
                changed = self.toolbar_layout.toggle_quick_action_bar();
            }
            LayoutEvent::ToggleRepeatAction => {
                self.toolbar_layout.toggle_repeat_action();
            }
        }
        if changed {
            let old_size = self.size();
            self.calculate_size();
            let new_size = self.size();
            old_size != new_size
        } else {
            false
        }
    }
}

#[derive(Clone, Debug)]
pub enum LayoutEvent {
    /// sync layout and whether to update the default layout
    SyncLayout(bool),
    ToggleSetting,
    ToggleImPicker,
    ToggleCandidateExpanded,
    CloseSubPanel,
    UpdateQuickActionBarState(QuickActionBarState),
    ToggleQuickActionBar,
    ToggleRepeatAction,
}

impl From<LayoutEvent> for Message {
    fn from(value: LayoutEvent) -> Self {
        Self::LayoutEvent(value)
    }
}
