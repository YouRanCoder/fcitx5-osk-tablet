//! In this layout, the unit of length is not pixel or meter. It is 1/8 of a normal
//! key's width.

use getset::{CopyGetters, Getters};
use iced::{
    Color, Element, Font, Length, Padding, Pixels, Size, Theme,
    advanced::svg::Handle as SvgHandle,
    alignment::{Horizontal, Vertical},
    border, padding,
    widget::{
        Button, Column, Container, PickList, Row, Scrollable, Slider, Space, Svg, Text, Toggler,
        button::{
            Catalog as ButtonCatalog, DEFAULT_PADDING, Status as ButtonStatus, Style as ButtonStyle,
        },
        container::Style as ContainerStyle,
        pick_list::{Catalog as PickListCatalog, Status as PickListStatus, Style as PickListStyle},
        scrollable::{Direction, Scrollbar},
        text::Shaping,
        text_input::{Catalog as TextInputCatalog, TextInput},
    },
    window::Id,
};
use num_traits::FromPrimitive;
use serde::{
    Deserialize, Deserializer, Serialize, Serializer,
    de::{self, Error, Unexpected, Visitor},
};

use std::{
    collections::HashMap,
    fmt::{Debug, Display, Formatter, Result as FmtResult},
    ops::{Add, AddAssign, Div, Mul, Sub, SubAssign},
    path::PathBuf,
    rc::Rc,
    result::Result as StdResult,
    str::FromStr,
    sync::Arc,
    time::Duration,
};

use crate::{
    app::{KeyboardNotification, Message},
    config::{IndicatorDisplay, QuickActionBarState},
    dbus::server::ImPanelEvent,
    state::{
        ActivePanel, BoolDesc, CloseOpSource, DynamicEnumDesc, EnumDesc, Field, FieldType, ImEvent,
        KeyboardEvent, LayoutEvent, MultiSelectionDesc, OwnedEnumDesc, RangeDesc, StateExtractor,
        StepDesc, StoreEvent, TextDesc, UpdateConfigEvent, ValueAndDescription, WindowEvent,
        WindowManagerEvent,
    },
    store::IdAndConfigPath,
    theme::ThemeStyle,
    widget::{
        self, AdvancedMovableList, AdvancedMovableListStyleFns, ButtonDummyCb,
        CloneableButtonStyleFn, ExtButton, ExtButtonCatalog, ExtPickList as _, IconKind, Movable,
        MovableList, Toggle, ToggleCondition, candidate_item_button_style, icon, icon_colored,
        toolbar_icon_button_style, toolbar_pill_button_style,
    },
    window::WindowManagerMode,
};

#[derive(Clone, Copy, PartialEq, PartialOrd)]
pub struct KLength(f32);

impl KLength {
    pub fn val(&self) -> f32 {
        self.0
    }
}

impl Default for KLength {
    fn default() -> Self {
        Self(0.)
    }
}

impl Display for KLength {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        f.write_str(&format!("k({})", self.0))
    }
}

impl Debug for KLength {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        Display::fmt(&self, f)
    }
}

impl Sub<u32> for KLength {
    type Output = Self;

    fn sub(self, rhs: u32) -> Self::Output {
        Self(self.0 - rhs as f32)
    }
}

impl Mul<u32> for KLength {
    type Output = Self;

    fn mul(self, rhs: u32) -> Self::Output {
        Self(self.0 * rhs as f32)
    }
}

impl Div<u32> for KLength {
    type Output = Self;

    fn div(self, rhs: u32) -> Self::Output {
        Self(self.0 / rhs as f32)
    }
}

impl Mul<KLength> for u32 {
    type Output = KLength;

    fn mul(self, rhs: KLength) -> Self::Output {
        KLength(self as f32 * rhs.0)
    }
}

impl Mul<&u32> for KLength {
    type Output = Self;

    fn mul(self, rhs: &u32) -> Self::Output {
        Self(self.0 * (*rhs) as f32)
    }
}

impl Mul<KLength> for &u32 {
    type Output = KLength;

    fn mul(self, rhs: KLength) -> Self::Output {
        KLength((*self) as f32 * rhs.0)
    }
}

impl Mul<f32> for KLength {
    type Output = Self;

    fn mul(self, rhs: f32) -> Self::Output {
        Self(self.0 * rhs)
    }
}

impl Div<f32> for KLength {
    type Output = Self;

    fn div(self, rhs: f32) -> Self::Output {
        Self(self.0 / rhs)
    }
}

impl Add for KLength {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        KLength(self.0 + rhs.0)
    }
}

impl Sub for KLength {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        KLength(self.0 - rhs.0)
    }
}

impl Mul for KLength {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self::Output {
        KLength(self.0 * rhs.0)
    }
}

impl Div for KLength {
    type Output = Self;

    fn div(self, rhs: Self) -> Self::Output {
        KLength(self.0 / rhs.0)
    }
}

impl AddAssign for KLength {
    fn add_assign(&mut self, rhs: Self) {
        self.0 += rhs.0;
    }
}

impl SubAssign for KLength {
    fn sub_assign(&mut self, rhs: Self) {
        self.0 -= rhs.0;
    }
}

impl<'de> Deserialize<'de> for KLength {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct KLengthVisitor;

        impl<'de> Visitor<'de> for KLengthVisitor {
            type Value = KLength;

            fn expecting(&self, formatter: &mut Formatter) -> FmtResult {
                formatter.write_str("a u32 or f32")
            }

            fn visit_i64<E>(self, v: i64) -> Result<KLength, E>
            where
                E: de::Error,
            {
                Ok(KLength(v as f32))
            }

            fn visit_f64<E>(self, v: f64) -> Result<KLength, E>
            where
                E: de::Error,
            {
                Ok(KLength(v as f32))
            }
        }

        deserializer.deserialize_f32(KLengthVisitor)
    }
}

impl Serialize for KLength {
    fn serialize<S>(&self, serializer: S) -> StdResult<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_f32(self.0)
    }
}

impl From<KLength> for Pixels {
    fn from(value: KLength) -> Self {
        value.0.into()
    }
}

impl From<KLength> for Length {
    fn from(value: KLength) -> Self {
        value.0.into()
    }
}

impl From<f32> for KLength {
    fn from(value: f32) -> Self {
        KLength(value)
    }
}

pub trait FromKLengthSize {
    fn to_iced_size(self) -> Size;
}

impl FromKLengthSize for Size<KLength> {
    fn to_iced_size(self) -> Size {
        Size::new(self.width.0, self.height.0)
    }
}

#[derive(Deserialize, CopyGetters, Getters)]
pub struct KeyAreaLayout {
    path: Option<PathBuf>,
    #[getset(get = "pub")]
    name: String,
    /// vertical space between rows
    #[serde(alias = "spacing", default = "KeyAreaLayout::default_spacing_u")]
    spacing_u: u32,
    elements: Vec<KeyRow>,
    #[getset(get = "pub")]
    key_mappings: HashMap<String, KeyId>,
    #[serde(
        alias = "primary_text_size",
        default = "KeyAreaLayout::default_primary_text_size_u"
    )]
    #[getset(get_copy = "pub")]
    primary_text_size_u: u32,
    #[serde(
        alias = "secondary_text_size",
        default = "KeyAreaLayout::default_secondary_text_size_u"
    )]
    #[getset(get_copy = "pub")]
    secondary_text_size_u: u32,
    #[serde(
        alias = "popup_key_width",
        default = "KeyAreaLayout::default_popup_key_width_u"
    )]
    #[getset(get_copy = "pub")]
    popup_key_width_u: u32,
    #[serde(
        alias = "popup_key_height",
        default = "KeyAreaLayout::default_popup_key_height_u"
    )]
    #[getset(get_copy = "pub")]
    popup_key_height_u: u32,
    #[serde(
        alias = "min_toolbar_height",
        default = "KeyAreaLayout::default_min_toolbar_height_u"
    )]
    #[getset(get_copy = "pub")]
    min_toolbar_height_u: u32,
    #[getset(get = "pub")]
    font: Option<String>,
}

impl KeyAreaLayout {
    fn default_spacing_u() -> u32 {
        1
    }

    fn default_primary_text_size_u() -> u32 {
        3
    }

    fn default_popup_key_width_u() -> u32 {
        8
    }

    fn default_popup_key_height_u() -> u32 {
        6
    }

    fn default_secondary_text_size_u() -> u32 {
        2
    }

    fn default_min_toolbar_height_u() -> u32 {
        6
    }

    pub fn width_u(&self) -> u32 {
        self.elements.iter().map(KeyRow::width_u).max().unwrap_or(0)
    }

    pub fn height_u(&self) -> u32 {
        if self.elements.is_empty() {
            return 0;
        }
        let mut height_u = self.spacing_u * (self.elements.len() as u32 - 1);
        height_u += self.elements.iter().map(KeyRow::height_u).sum::<u32>();
        height_u
    }

    #[allow(dead_code)]
    pub fn size(&self, unit: KLength) -> (KLength, KLength) {
        self.size_with_row_spacing(unit, None)
    }

    pub fn size_with_row_spacing(
        &self,
        unit: KLength,
        row_spacing: Option<f32>,
    ) -> (KLength, KLength) {
        let width = self.width_u() * unit;
        if self.elements.is_empty() {
            return (width, KLength::default());
        }
        let row_gap = row_spacing.unwrap_or((self.spacing_u * unit).val());
        let rows_height = self
            .elements
            .iter()
            .map(KeyRow::height_u)
            .sum::<u32>()
            * unit;
        let total_gaps = row_gap * (self.elements.len() as f32 - 1.0);
        (width, rows_height + KLength::from(total_gaps))
    }

    #[allow(dead_code)]
    pub fn to_element<'b>(
        &self,
        unit: KLength,
        state: &'b dyn StateExtractor,
    ) -> impl Into<Element<'b, Message>> {
        self.to_element_with_row_spacing(unit, None, state)
    }

    pub fn to_element_with_row_spacing<'b>(
        &self,
        unit: KLength,
        row_spacing: Option<f32>,
        state: &'b dyn StateExtractor,
    ) -> impl Into<Element<'b, Message>> {
        let spacing = row_spacing.unwrap_or((self.spacing_u * unit).val());
        let mut col = Column::new()
            .spacing(spacing)
            .align_x(Horizontal::Center);

        for key_row in &self.elements {
            col = col.push(key_row.to_element(unit, state));
        }

        col
    }
}

impl IdAndConfigPath for KeyAreaLayout {
    type IdType = String;

    fn id(&self) -> &Self::IdType {
        &self.name
    }

    fn path(&self) -> Option<&PathBuf> {
        self.path.as_ref()
    }

    fn set_path<T: Into<PathBuf>>(&mut self, path: T) {
        self.path = Some(path.into());
    }
}

#[derive(Getters)]
pub struct KeyId {
    #[getset(get = "pub")]
    key_set: Option<String>,
    #[getset(get = "pub")]
    key_name: String,
}

impl<'de> Deserialize<'de> for KeyId {
    fn deserialize<D>(deserializer: D) -> StdResult<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s: String = Deserialize::deserialize(deserializer)?;
        let items: Vec<_> = s.splitn(3, ':').collect();
        match items.len() {
            0 => unreachable!("it shouldn't be empty after split"),
            1 => Ok(Self {
                key_set: None,
                key_name: items[0].to_string(),
            }),
            2 => Ok(Self {
                key_set: Some(items[0].to_string()),
                key_name: items[1].to_string(),
            }),
            3.. => Err(Error::invalid_value(
                Unexpected::Char(':'),
                &"the value contains more than one ':'",
            )),
        }
    }
}

#[derive(Deserialize)]
pub struct KeyRow {
    #[serde(alias = "height")]
    height_u: u32,
    #[serde(alias = "spacing")]
    /// horizontal space between elements
    spacing_u: u32,
    elements: Vec<KeyRowElement>,
}

impl KeyRow {
    fn width_u(&self) -> u32 {
        if self.elements.is_empty() {
            return 0;
        }
        let mut width_u = self.spacing_u * (self.elements.len() as u32 - 1);
        width_u += self
            .elements
            .iter()
            .map(KeyRowElement::width_u)
            .sum::<u32>();
        width_u
    }

    fn height_u(&self) -> u32 {
        self.height_u
    }

    fn to_element<'b>(
        &self,
        unit: KLength,
        state: &'b dyn StateExtractor,
    ) -> impl Into<Element<'b, Message>> {
        let mut row = Row::new()
            .spacing(self.spacing_u * unit)
            .align_y(Vertical::Center)
            .height(self.height_u * unit);
        for element in &self.elements {
            row = row.push(element.to_element(self.height_u, unit, state));
        }
        row
    }
}

pub enum KeyRowElement {
    Padding(u32),
    Key {
        width_u: u32,
        height_u: Option<u32>,
        name: Arc<str>,
    },
}

impl KeyRowElement {
    fn width_u(&self) -> u32 {
        match self {
            KeyRowElement::Padding(n) => *n,
            KeyRowElement::Key {
                width_u,
                height_u: _height,
                name: _name,
            } => *width_u,
        }
    }

    fn to_element<'b>(
        &self,
        max_height_u: u32,
        unit: KLength,
        state: &'b dyn StateExtractor,
    ) -> Element<'b, Message> {
        match self {
            KeyRowElement::Padding(width_u) => Space::new().width(width_u * unit).into(),
            KeyRowElement::Key {
                width_u,
                height_u,
                name,
            } => {
                let mut height_u = height_u.unwrap_or(max_height_u);
                if height_u > max_height_u {
                    tracing::warn!(
                        "key[{name}] is too high: {height_u}, updated to: {}",
                        max_height_u
                    );
                    height_u = max_height_u;
                }
                tracing::trace!(
                    "key: {}, width: {}, height: {}",
                    name,
                    width_u * unit,
                    height_u * unit
                );
                state
                    .keyboard()
                    .key(state, name.clone(), unit, (width_u * unit, height_u * unit))
            }
        }
    }
}

impl<'de> Deserialize<'de> for KeyRowElement {
    fn deserialize<D>(deserializer: D) -> StdResult<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s: String = Deserialize::deserialize(deserializer)?;
        let mut items = s.splitn(2, ':');
        let typ = items.next().unwrap_or("");
        if typ == "p" {
            let width_u = items.next().unwrap_or("1");
            match width_u.parse() {
                Ok(n) => Ok(KeyRowElement::Padding(n)),
                Err(_) => Err(Error::invalid_value(
                    Unexpected::Str(width_u),
                    &"it should end with an empty string or a u32 integer",
                )),
            }
        } else if typ.starts_with("k") {
            let width_u = items.next().unwrap_or("8");
            let width_u = match width_u.parse() {
                Ok(n) => n,
                Err(_) => {
                    return Err(Error::invalid_value(
                        Unexpected::Str(width_u),
                        &"width should be empty or a u32 integer",
                    ));
                }
            };
            let height_u = items
                .next()
                .map(|s| {
                    s.parse().map_err(|_| {
                        Error::invalid_value(
                            Unexpected::Str(s),
                            &"height should be empty or a u32 integer",
                        )
                    })
                })
                .transpose()?;
            Ok(KeyRowElement::Key {
                height_u,
                width_u,
                name: typ.into(),
            })
        } else {
            Err(Error::invalid_value(
                Unexpected::Str(typ),
                &"it starts with 'p' or 'k'",
            ))
        }
    }
}

pub struct ToolbarLayout {
    height_u: u32,
    quick_action_bar_state: QuickActionBarState,
    quick_action_bar_shown: bool,
    repeat_action_shown: bool,
}

impl ToolbarLayout {
    pub fn new(min_toolbar_height_u: u32, quick_action_bar_state: QuickActionBarState) -> Self {
        let mut res = Self {
            height_u: 1,
            quick_action_bar_state,
            quick_action_bar_shown: false,
            repeat_action_shown: false,
        };
        // make sure height_u is valid
        res.update_height_u(min_toolbar_height_u);
        res.update_quick_action_bar_state(quick_action_bar_state);
        res
    }

    pub fn update_height_u(&mut self, min_toolbar_height_u: u32) {
        self.height_u = 1.max(min_toolbar_height_u)
    }

    pub fn update_quick_action_bar_state(
        &mut self,
        quick_action_bar_state: QuickActionBarState,
    ) -> bool {
        let shown = self.quick_action_bar_shown;
        self.quick_action_bar_state = quick_action_bar_state;
        self.quick_action_bar_shown = quick_action_bar_state == QuickActionBarState::On;
        self.quick_action_bar_shown != shown
    }

    pub fn toggle_quick_action_bar(&mut self) -> bool {
        if self.quick_action_bar_state == QuickActionBarState::Toggle {
            self.quick_action_bar_shown = !self.quick_action_bar_shown;
            true
        } else {
            false
        }
    }

    pub fn toggle_repeat_action(&mut self) {
        self.repeat_action_shown = !self.repeat_action_shown;
    }

    pub fn height_u(&self) -> u32 {
        if self.quick_action_bar_shown {
            // toolbar(height_u) + quick action bar(height_u + 2)
            self.height_u * 2 + 2
        } else {
            self.height_u
        }
    }

    pub fn to_element<'a, 'b>(
        &'a self,
        params: &'a ToElementCommonParams<'b>,
        unit: KLength,
        candidate_font: Font,
        font_size_u: u32,
    ) -> Element<'b, Message> {
        let state = params.state;
        let theme_style = *state.theme_style();
        let height = self.height_u * unit;
        let inner_height = (height.val() - 1.0).max(1.0);
        let font_size = font_size_u * unit;
        let mut column = Column::new().spacing(unit.val() * 0.5);
        let base = if params.state.im().has_preedit()
            || params.state.im().candidate_area_state().has_candidate()
        {
            self.candidate_element(params, unit, candidate_font, font_size)
        } else {
            self.toolbar_element(params, unit, font_size)
        };
        let divider_color = theme_style.border_color.scale_alpha(0.32);
        let divider = Container::new(Space::new().width(Length::Fill).height(1.0)).style(
            move |_theme| ContainerStyle {
                background: Some(divider_color.into()),
                ..Default::default()
            },
        );
        column = column.push(
            Column::new()
                .height(height)
                .width(Length::Fill)
                .push(Container::new(base).height(inner_height).width(Length::Fill))
                .push(divider),
        );
        if self.quick_action_bar_shown {
            column = column.push(
                Container::new(self.quick_action_bar_element(params, unit, font_size))
                    .center_y(height + KLength::from(unit.val() * 1.5))
                    .style(container_transparent_style(state)),
            );
        }
        column.into()
    }

    fn candidate_element<'a, 'b>(
        &'a self,
        params: &'a ToElementCommonParams<'b>,
        unit: KLength,
        font: Font,
        font_size: KLength,
    ) -> Element<'b, Message> {
        let theme_style = *params.state.theme_style();
        let im = params.state.im();
        let state = im.candidate_area_state();
        let active_panel = params.state.active_panel();
        let spacing = 8.0_f32;
        let icon_size = (font_size.val() * 0.92).clamp(15.0, 22.0);
        let nav_btn_w = (self.height_u as f32 * unit.val() * 0.85).clamp(36.0, 48.0);
        let btn_h = (self.height_u as f32 * unit.val() - 5.0).max(28.0);
        let total_w = params.state.available_candidate_width().val();
        let candidate_list = state.candidate_list();

        let preedit_info = if im.has_preedit() {
            let (before, after, show_caret) = im.preedit_parts();
            let raw_w = estimate_text_width(before, font_size.val() * 0.9)
                + estimate_text_width(after, font_size.val() * 0.9)
                + if show_caret { 4.0 } else { 0.0 }
                + 20.0;
            let pill_w = raw_w.min((total_w * 0.34).max(72.0)).max(36.0);
            let pill = build_preedit_pill(
                before,
                after,
                show_caret,
                font,
                (font_size.val() * 0.88).clamp(12.0, 18.0),
                btn_h,
                theme_style,
            );
            Some((pill, pill_w))
        } else {
            None
        };

        // Preedit-only state (before candidates arrive)
        if candidate_list.is_empty() {
            let indicator_message: Option<Message> = match params.state.indicator_display() {
                IndicatorDisplay::Auto => Some(WindowManagerEvent::OpenIndicator.into()),
                IndicatorDisplay::AlwaysOn => {
                    Some(WindowManagerEvent::CloseKeyboard(CloseOpSource::UserAction).into())
                }
                IndicatorDisplay::AlwaysOff => {
                    if params.state.window_manager_mode() == WindowManagerMode::KwinLockScreen {
                        Some(ImPanelEvent::NewVisibleRequest(false).into())
                    } else {
                        Some(WindowManagerEvent::CloseKeyboard(CloseOpSource::UserAction).into())
                    }
                }
            };
            let mut row = Row::new()
                .height(Length::Fill)
                .width(Length::Fill)
                .spacing(spacing)
                .align_y(Vertical::Center);
            if let Some((pill, _)) = preedit_info {
                row = row.push(pill);
            }
            row = row.push(Space::new().width(Length::Fill));
            if let Some(message) = indicator_message {
                row = row.push(
                    svg_toolbar_btn(IconKind::HideKeyboard, icon_size, nav_btn_w, theme_style, false)
                        .on_release_with(Some(move || message.clone())),
                );
            }
            return row.into();
        }

        // Reserve space for preedit (if any) + < (left), > and Expand/Collapse (right) + gaps
        let preedit_reserve = preedit_info
            .as_ref()
            .map(|(_, w)| *w + spacing)
            .unwrap_or(0.0);
        let reserved = preedit_reserve + nav_btn_w * 3.0 + spacing * 4.0;
        let available_candidate_width = (total_w - reserved).max(60.0);

        let (consumed, use_scroll) = if state.is_paged() {
            (candidate_list.len().max(1), true)
        } else {
            let mut consumed = 0usize;
            let mut used_width = 0.0_f32;
            for candidate in candidate_list {
                let est_w = estimate_candidate_width(candidate, font_size.val());
                let next_w = if consumed == 0 {
                    est_w
                } else {
                    used_width + spacing + est_w
                };
                if consumed > 0 && next_w > available_candidate_width {
                    break;
                }
                used_width = next_w;
                consumed += 1;
            }
            let consumed = consumed.max(1).min(candidate_list.len());
            (consumed, consumed == 1 && candidate_list.len() > 1)
        };

        let global_cursor = state.global_cursor_index().max(0) as usize;
        let cursor_in_slice =
            global_cursor >= state.cursor() && global_cursor < state.cursor() + consumed;
        let highlight_idx = if cursor_in_slice {
            global_cursor
        } else {
            state.cursor()
        };

        // Do NOT set height(Length::Fill) on candidate_row when inside a horizontal Scrollable
        let mut candidate_row = Row::new().spacing(spacing).align_y(Vertical::Center);

        let mut index = state.cursor();
        #[allow(clippy::explicit_counter_loop)]
        for candidate in &candidate_list[..consumed.min(candidate_list.len())] {
            let is_primary = index == highlight_idx;
            candidate_row = candidate_row.push(
                candidate_pill_btn(candidate, font, font_size, btn_h, is_primary, theme_style)
                    .on_release_with(Some(move || ImEvent::SelectCandidate(index).into())),
            );
            index += 1;
        }

        let prev_message: Option<Message> = if state.cursor() > 0 || state.has_prev_in_fcitx5() {
            Some(ImEvent::PrevCandidates.into())
        } else {
            None
        };

        let next_message: Option<Message> =
            if consumed < candidate_list.len() || state.has_next_in_fcitx5() {
                Some(ImEvent::NextCandidates(consumed + state.cursor()).into())
            } else {
                None
            };

        let candidate_element: Element<_> = if use_scroll {
            Scrollable::with_direction(
                Container::new(candidate_row).align_y(Vertical::Center),
                Direction::Horizontal(Scrollbar::new().width(2).scroller_width(2).spacing(1)),
            )
            .style(widget::scrollable_style)
            .width(Length::Fill)
            .into()
        } else {
            candidate_row.into()
        };

        let expand_icon = if active_panel == ActivePanel::CandidateExpanded {
            IconKind::ChevronUp
        } else {
            IconKind::ChevronDown
        };

        let mut row = Row::new()
            .height(Length::Fill)
            .width(Length::Fill)
            .spacing(spacing * 0.65)
            .align_y(Vertical::Center);

        if let Some((pill, _)) = preedit_info {
            row = row.push(pill);
        }
        row = row.push(
            svg_toolbar_btn(
                IconKind::ChevronLeft,
                icon_size,
                nav_btn_w,
                theme_style,
                false,
            )
            .on_release_with(prev_message.map(|message| move || message.clone())),
        );
        row = row.push(
            Container::new(candidate_element)
                .width(Length::Fill)
                .height(Length::Fill)
                .align_x(Horizontal::Left)
                .align_y(Vertical::Center),
        );
        row = row.push(
            svg_toolbar_btn(
                IconKind::ChevronRight,
                icon_size,
                nav_btn_w,
                theme_style,
                false,
            )
            .on_release_with(next_message.map(|message| move || message.clone())),
        );
        row = row.push(
            svg_toolbar_btn(
                expand_icon,
                icon_size,
                nav_btn_w,
                theme_style,
                active_panel == ActivePanel::CandidateExpanded,
            )
            .on_release_with(Some(|| LayoutEvent::ToggleCandidateExpanded.into())),
        );

        Container::new(row)
            .width(Length::Fill)
            .height(Length::Fill)
            .align_y(Vertical::Center)
            .into()
    }

    fn toolbar_element<'a, 'b>(
        &'a self,
        params: &'a ToElementCommonParams<'b>,
        unit: KLength,
        font_size: KLength,
    ) -> Element<'b, Message> {
        let state = params.state;
        let theme_style = *state.theme_style();
        let active_panel = state.active_panel();
        let icon_size = (font_size.val() * 0.92).clamp(15.0, 22.0);
        let btn_w = (self.height_u as f32 * unit.val() * 0.92).clamp(38.0, 50.0);
        let gap = (unit.val() * 0.8).clamp(5.0, 10.0);

        // Left zone: unified capsule housing Globe (quick cycle IM) + CN/EN badge (IM picker)
        let next_im = state.im().next_im_name();
        let globe_btn = svg_toolbar_btn(IconKind::Globe, icon_size, btn_w - 4.0, theme_style, false)
            .on_release_with(Some(move || match next_im.clone() {
                Some(im) => ImEvent::SelectIm(im).into(),
                None => LayoutEvent::ToggleImPicker.into(),
            }));

        let (im_badge, is_accent_im) = state.im().cur_im_badge();
        let im_menu_open = active_panel == ActivePanel::ImPicker;
        let im_badge_btn = ExtButton::new(
            Container::new(
                Text::new(im_badge)
                    .size((font_size.val() * 0.82).clamp(13.0, 18.0))
                    .shaping(Shaping::Advanced),
            )
            .center_y(Length::Fill)
            .center_x(Length::Shrink),
        )
        .height(Length::Fill)
        .padding(padding::horizontal(11.0))
        .style(toolbar_pill_button_style(
            theme_style,
            im_menu_open || is_accent_im,
        ))
        .on_release_with(Some(|| LayoutEvent::ToggleImPicker.into()));

        let capsule_radius = theme_style.key_radius.min(10.0);
        let left_zone = Container::new(
            Row::new()
                .spacing(3.0)
                .height(Length::Fill)
                .align_y(Vertical::Center)
                .push(globe_btn)
                .push(im_badge_btn),
        )
        .padding(padding::horizontal(3.0).vertical(2.0))
        .height(Length::Fill)
        .style(move |_theme| ContainerStyle {
            background: Some(theme_style.toolbar_pill_background.scale_alpha(0.95).into()),
            border: border::rounded(capsule_radius)
                .width(1.0)
                .color(theme_style.border_color.scale_alpha(0.55)),
            ..Default::default()
        });

        // Center zone: minimalist drag handle pill (long-press to unlock & drag float keyboard)
        let window_id = params.window_id;
        let movable = state.movable(window_id);
        let handle_color = if movable {
            theme_style.accent
        } else {
            theme_style.drag_handle_color
        };
        let drag_pill = Container::new(Space::new().width(44.0).height(4.0)).style(move |_theme| {
            ContainerStyle {
                background: Some(handle_color.into()),
                border: border::rounded(2.0),
                ..Default::default()
            }
        });
        let center_zone = Toggle::new(
            Movable::new(
                Container::new(drag_pill)
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .center_x(Length::Fill)
                    .center_y(Length::Fill),
                move |delta| {
                    state
                        .new_position_message(window_id, delta)
                        .unwrap_or(Message::Nothing)
                },
                movable,
            )
            .on_move_end(WindowEvent::SetMovable(window_id, false).into()),
            ToggleCondition::LongPress(Duration::from_millis(350)),
        )
        .on_toggle(WindowEvent::SetMovable(window_id, !movable).into());

        // Right zone: optional Quick Action toggle, Settings, Hide Keyboard
        let mut right_zone = Row::new()
            .spacing(gap * 0.75)
            .height(Length::Fill)
            .align_y(Vertical::Center);

        if self.quick_action_bar_state == QuickActionBarState::Toggle {
            right_zone = right_zone.push(
                svg_toolbar_btn(
                    IconKind::QuickAction,
                    icon_size,
                    btn_w,
                    theme_style,
                    self.quick_action_bar_shown,
                )
                .on_release_with(Some(|| LayoutEvent::ToggleQuickActionBar.into())),
            );
        }

        right_zone = right_zone.push(
            svg_toolbar_btn(
                IconKind::Settings,
                icon_size,
                btn_w,
                theme_style,
                active_panel == ActivePanel::Settings,
            )
            .on_release_with(Some(|| LayoutEvent::ToggleSetting.into())),
        );

        let indicator_message: Option<Message> = match state.indicator_display() {
            IndicatorDisplay::Auto => Some(WindowManagerEvent::OpenIndicator.into()),
            IndicatorDisplay::AlwaysOn => {
                Some(WindowManagerEvent::CloseKeyboard(CloseOpSource::UserAction).into())
            }
            IndicatorDisplay::AlwaysOff => {
                if state.window_manager_mode() == WindowManagerMode::KwinLockScreen {
                    Some(ImPanelEvent::NewVisibleRequest(false).into())
                } else {
                    Some(WindowManagerEvent::CloseKeyboard(CloseOpSource::UserAction).into())
                }
            }
        };
        if let Some(message) = indicator_message {
            right_zone = right_zone.push(
                svg_toolbar_btn(IconKind::HideKeyboard, icon_size, btn_w, theme_style, false)
                    .on_release_with(Some(move || message.clone())),
            );
        }

        Row::new()
            .width(Length::Fill)
            .height(Length::Fill)
            .align_y(Vertical::Center)
            .spacing(gap)
            .push(left_zone)
            .push(center_zone)
            .push(right_zone)
            .into()
    }

    fn quick_action_bar_element<'a, 'b>(
        &'a self,
        params: &'a ToElementCommonParams<'b>,
        unit: KLength,
        font_size: KLength,
    ) -> Element<'b, Message> {
        let state = params.state;
        let mut row = Row::new()
            .height(Length::Fill)
            .spacing(unit * 2)
            .padding(Padding::new(unit.val()))
            .align_y(Vertical::Center);
        row = row.push(
            custom_action_button("Reload", None, font_size, None)
                .style(ext_button_transparent_style(state))
                .on_release_with(Some(|| StoreEvent::Load(true).into())),
        );
        row = row.push(self.combo_action_element(params, unit, font_size));
        row = row.push(self.repeat_action_element(params, unit, font_size));
        for custom_action in params.state.keyboard().custom_actions() {
            row = row.push(self.custom_action_element(state, font_size, &custom_action.0));
        }
        Container::new(
            Scrollable::with_direction(
                row,
                Direction::Horizontal(Scrollbar::new().width(unit).scroller_width(unit).spacing(2)),
            )
            .style(widget::scrollable_style),
        )
        .height(Length::Fill)
        .width(Length::Fill)
        .into()
    }

    fn combo_action_element<'a, 'b>(
        &'a self,
        params: &'a ToElementCommonParams<'b>,
        unit: KLength,
        font_size: KLength,
    ) -> Element<'b, Message> {
        let state = params.state;
        let font = state.keyboard().default_font();
        let is_combo_mode = state.keyboard().is_combo_mode();
        let content = Row::new()
            .align_y(Vertical::Center)
            .push(
                Text::new("Combo")
                    .size(font_size)
                    .shaping(Shaping::Advanced),
            )
            .spacing(unit)
            .push(
                Toggler::new(is_combo_mode)
                    .size(font_size)
                    .style(widget::toggler_style)
                    .on_toggle(|_| KeyboardEvent::ToggleComboMode.into()),
            );
        if is_combo_mode {
            Row::new()
                .spacing(unit)
                .push(widget::center_y_button_container(state, content))
                .push(
                    custom_action_button("Release", Some(font), font_size, Some(Shaping::Advanced))
                        .style(ext_button_transparent_style(state))
                        .on_release_with(Some(|| KeyboardEvent::InsertComboKeyRelease.into())),
                )
                .push(
                    custom_action_button(
                        "ReleaseAll",
                        Some(font),
                        font_size,
                        Some(Shaping::Advanced),
                    )
                    .style(ext_button_transparent_style(state))
                    .on_release_with(Some(|| KeyboardEvent::InsertComboKeyReleaseAll.into())),
                )
                .into()
        } else {
            widget::center_y_button_container(state, content).into()
        }
    }

    fn repeat_action_element<'a, 'b>(
        &'a self,
        params: &'a ToElementCommonParams<'b>,
        unit: KLength,
        font_size: KLength,
    ) -> Element<'b, Message> {
        let state = params.state;
        let font = state.keyboard().default_font();
        let content = Row::new()
            .align_y(Vertical::Center)
            .push(
                Text::new("Repeat")
                    .size(font_size)
                    .shaping(Shaping::Advanced),
            )
            .spacing(unit)
            .push(
                Toggler::new(self.repeat_action_shown)
                    .size(font_size)
                    .style(widget::toggler_style)
                    .on_toggle(|_| LayoutEvent::ToggleRepeatAction.into()),
            );
        let repeat_keys = state.keyboard().repeat_keys();
        if self.repeat_action_shown && !repeat_keys.is_empty() {
            let repeat_serial = params.state.keyboard().repeat_serial();
            let mut texts = Row::new()
                .padding(padding::horizontal(1.5 * font_size.val()))
                .push(
                    Text::new(repeat_keys[0].to_string())
                        .font(repeat_keys[0].font().unwrap_or(font))
                        .shaping(Shaping::Advanced)
                        .size(font_size),
                );
            for key in repeat_keys.iter().skip(1) {
                texts = texts.push(
                    Text::new(" + ".to_string())
                        .font(font)
                        .shaping(Shaping::Advanced)
                        .size(font_size),
                );
                texts = texts.push(
                    Text::new(key.to_string())
                        .font(key.font().unwrap_or(font))
                        .shaping(Shaping::Advanced)
                        .size(font_size),
                );
            }
            Row::new()
                .spacing(unit)
                .align_y(Vertical::Center)
                .push(widget::center_y_button_container(state, content))
                .push(
                    ExtButton::new(Container::new(texts).center_y(Length::Fill))
                        .padding(DEFAULT_PADDING.vertical(0))
                        .style(ext_button_transparent_style(state))
                        .on_release_with(Some(|| KeyboardEvent::StopRepeating.into()))
                        .on_press_with(Some(move || {
                            KeyboardEvent::RepeatComboKeys((
                                repeat_serial,
                                Duration::from_millis(500),
                            ))
                            .into()
                        })),
                )
                .into()
        } else {
            widget::center_y_button_container(state, content).into()
        }
    }

    fn custom_action_element<'b>(
        &self,
        state: &'b dyn StateExtractor,
        font_size: KLength,
        custom_action_name: &'b Arc<str>,
    ) -> Element<'b, Message> {
        let cloned_name = custom_action_name.clone();
        custom_action_button(custom_action_name, None, font_size, Some(Shaping::Advanced))
            .style(ext_button_transparent_style(state))
            .on_release_with(Some(move || {
                KeyboardEvent::ClickCustomAction(cloned_name.clone()).into()
            }))
            .into()
    }
}

pub struct ImPickerLayout;

impl ImPickerLayout {
    pub fn to_element<'a, 'b>(
        &'a self,
        params: &'a ToElementCommonParams<'b>,
        unit: KLength,
        font_size_u: u32,
    ) -> Element<'b, Message> {
        let state = params.state;
        let theme_style = *state.theme_style();
        let text_size = (font_size_u as f32 * unit.val()).clamp(14.0, 20.0);
        let current = state.im().im_name().map(String::as_str);

        let header = Row::new()
            .width(Length::Fill)
            .align_y(Vertical::Center)
            .spacing(8.0)
            .push(icon_colored(IconKind::Globe, text_size, theme_style.accent))
            .push(
                Text::new("输入法 / Input Method")
                    .size(text_size)
                    .color(theme_style.text)
                    .shaping(Shaping::Advanced),
            )
            .push(Space::new().width(Length::Fill))
            .push(
                ExtButton::new(
                    Container::new(
                        Text::new("返回")
                            .size(text_size * 0.85)
                            .shaping(Shaping::Advanced),
                    )
                    .padding(padding::horizontal(12.0))
                    .center_y(Length::Fill),
                )
                .height(36.0)
                .style(toolbar_pill_button_style(theme_style, false))
                .on_release_with(Some(|| LayoutEvent::CloseSubPanel.into())),
            );

        let mut list = Column::new().spacing(8.0).width(Length::Fill);
        let infos = state.im().im_infos();
        if infos.is_empty() {
            list = list.push(
                Container::new(
                    Text::new("未检测到可用输入法")
                        .size(text_size * 0.9)
                        .color(theme_style.secondary_text)
                        .shaping(Shaping::Advanced),
                )
                .padding(16.0)
                .center_x(Length::Fill),
            );
        } else {
            for im in infos {
                let is_current = current == Some(im.unique_name().as_str());
                let unique_name = im.unique_name().clone();
                let display_name = if !im.native_name().trim().is_empty() {
                    im.native_name().as_str()
                } else if !im.name().trim().is_empty() {
                    im.name().as_str()
                } else {
                    im.unique_name().as_str()
                };

                let mut item_row = Row::new()
                    .width(Length::Fill)
                    .align_y(Vertical::Center)
                    .spacing(12.0)
                    .push(
                        Column::new()
                            .spacing(2.0)
                            .width(Length::Fill)
                            .push(
                                Text::new(display_name.to_string())
                                    .size(text_size)
                                    .shaping(Shaping::Advanced),
                            )
                            .push(
                                Text::new(im.unique_name().clone())
                                    .size((text_size * 0.72).max(11.0))
                                    .color(if is_current {
                                        theme_style.accent.scale_alpha(0.85)
                                    } else {
                                        theme_style.secondary_text
                                    })
                                    .shaping(Shaping::Advanced),
                            ),
                    );
                if is_current {
                    item_row = item_row.push(icon_colored(
                        IconKind::Check,
                        text_size,
                        theme_style.accent,
                    ));
                }

                let btn = ExtButton::new(
                    Container::new(item_row)
                        .width(Length::Fill)
                        .padding(Padding::from([10.0, 14.0]))
                        .center_y(Length::Fill),
                )
                .width(Length::Fill)
                .height(48.0)
                .style(toolbar_pill_button_style(theme_style, is_current))
                .on_release_with(Some(move || ImEvent::SelectIm(unique_name.clone()).into()));

                list = list.push(btn);
            }
        }

        Column::new()
            .width(Length::Fill)
            .height(Length::Fill)
            .spacing(10.0)
            .push(header)
            .push(
                Scrollable::with_direction(
                    Container::new(list)
                        .width(Length::Fill)
                        .padding(padding::right(6.0)),
                    Direction::Vertical(Scrollbar::new().width(4).scroller_width(4).spacing(2)),
                )
                .style(widget::scrollable_style)
                .height(Length::Fill),
            )
            .into()
    }
}

pub struct ExpandedCandidateLayout;

impl ExpandedCandidateLayout {
    pub fn to_element<'a, 'b>(
        &'a self,
        params: &'a ToElementCommonParams<'b>,
        unit: KLength,
        font: Font,
        font_size_u: u32,
    ) -> Element<'b, Message> {
        let state = params.state;
        let theme_style = *state.theme_style();
        let cand_state = state.im().candidate_area_state();
        let candidate_list = cand_state.candidate_list();
        let text_size = (font_size_u as f32 * unit.val()).clamp(15.0, 22.0);
        let cols = if state.available_candidate_width().val() < 600.0 {
            4
        } else {
            5
        };

        let mut grid = Column::new().spacing(8.0).width(Length::Fill);
        let global_cursor = cand_state.global_cursor_index().max(0) as usize;
        let base_cursor = cand_state.cursor();

        for (row_idx, chunk) in candidate_list.chunks(cols).enumerate() {
            let mut row = Row::new().spacing(8.0).width(Length::Fill);
            for (col_idx, candidate) in chunk.iter().enumerate() {
                let index = base_cursor + row_idx * cols + col_idx;
                let is_primary =
                    index == global_cursor || (global_cursor < base_cursor && index == base_cursor);
                let mut texts = Row::new().align_y(Vertical::Center);
                for chars in candidate {
                    texts = texts.push(
                        Text::new(&chars.0)
                            .font(chars.1.unwrap_or(font))
                            .shaping(Shaping::Advanced)
                            .size(text_size),
                    );
                }
                row = row.push(
                    ExtButton::new(
                        Container::new(texts)
                            .center_x(Length::Fill)
                            .center_y(Length::Fill)
                            .padding(padding::horizontal(8.0)),
                    )
                    .width(Length::Fill)
                    .height(44.0)
                    .style(candidate_item_button_style(theme_style, is_primary))
                    .on_release_with(Some(move || ImEvent::SelectCandidate(index).into())),
                );
            }
            // Pad incomplete final row so grid columns stay balanced
            for _ in chunk.len()..cols {
                row = row.push(Space::new().width(Length::Fill));
            }
            grid = grid.push(row);
        }

        let mut root = Column::new()
            .width(Length::Fill)
            .height(Length::Fill)
            .spacing(8.0);

        if state.im().has_preedit() {
            let (before, after, show_caret) = state.im().preedit_parts();
            let header = Row::new()
                .width(Length::Fill)
                .align_y(Vertical::Center)
                .spacing(8.0)
                .push(build_preedit_pill(
                    before,
                    after,
                    show_caret,
                    font,
                    (text_size * 0.92).clamp(13.0, 18.0),
                    34.0,
                    theme_style,
                ))
                .push(Space::new().width(Length::Fill))
                .push(
                    ExtButton::new(
                        Container::new(
                            Text::new("收起")
                                .size(text_size * 0.85)
                                .shaping(Shaping::Advanced),
                        )
                        .padding(padding::horizontal(12.0))
                        .center_y(Length::Fill),
                    )
                    .height(34.0)
                    .style(toolbar_pill_button_style(theme_style, true))
                    .on_release_with(Some(|| LayoutEvent::CloseSubPanel.into())),
                );
            root = root.push(header);
        }

        root = root.push(
            Scrollable::with_direction(
                Container::new(grid)
                    .width(Length::Fill)
                    .padding(padding::right(6.0)),
                Direction::Vertical(Scrollbar::new().width(4).scroller_width(4).spacing(2)),
            )
            .style(widget::scrollable_style)
            .height(Length::Fill),
        );

        if cand_state.has_prev_in_fcitx5() || cand_state.has_next_in_fcitx5() {
            let prev_msg = cand_state
                .has_prev_in_fcitx5()
                .then(|| ImEvent::PrevCandidates.into());
            let next_msg = cand_state
                .has_next_in_fcitx5()
                .then(|| ImEvent::NextCandidates(base_cursor + candidate_list.len()).into());
            let pager = Row::new()
                .spacing(10.0)
                .width(Length::Fill)
                .align_y(Vertical::Center)
                .push(
                    ExtButton::new(
                        Container::new(
                            Text::new("上一页")
                                .size(text_size * 0.85)
                                .shaping(Shaping::Advanced),
                        )
                        .center(Length::Fill),
                    )
                    .width(Length::Fill)
                    .height(38.0)
                    .style(toolbar_pill_button_style(theme_style, false))
                    .on_release_with(prev_msg.map(|m: Message| move || m.clone())),
                )
                .push(
                    ExtButton::new(
                        Container::new(
                            Text::new("下一页")
                                .size(text_size * 0.85)
                                .shaping(Shaping::Advanced),
                        )
                        .center(Length::Fill),
                    )
                    .width(Length::Fill)
                    .height(38.0)
                    .style(toolbar_pill_button_style(theme_style, false))
                    .on_release_with(next_msg.map(|m: Message| move || m.clone())),
                )
                .push(
                    ExtButton::new(
                        Container::new(
                            Text::new("收起")
                                .size(text_size * 0.85)
                                .shaping(Shaping::Advanced),
                        )
                        .center(Length::Fill),
                    )
                    .width(88.0)
                    .height(38.0)
                    .style(toolbar_pill_button_style(theme_style, true))
                    .on_release_with(Some(|| LayoutEvent::CloseSubPanel.into())),
                );
            root = root.push(pager);
        }

        root.into()
    }
}

pub struct SettingLayout;

impl SettingLayout {
    pub fn to_element<'a, 'b>(
        &'a self,
        params: &'a ToElementCommonParams<'b>,
        unit: KLength,
        font_size_u: u32,
    ) -> Element<'b, Message> {
        let state = params.state;
        let theme_style = *state.theme_style();
        let text_size = font_size_u * unit;
        let label_size = text_size.val().clamp(13.0, 18.0);

        let header = Row::new()
            .width(Length::Fill)
            .align_y(Vertical::Center)
            .spacing(8.0)
            .push(icon_colored(
                IconKind::Settings,
                label_size,
                theme_style.accent,
            ))
            .push(
                Text::new("设置 / Settings")
                    .size(label_size)
                    .color(theme_style.text)
                    .shaping(Shaping::Advanced),
            )
            .push(Space::new().width(Length::Fill))
            .push(
                ExtButton::new(
                    Container::new(
                        Text::new("返回")
                            .size(label_size * 0.85)
                            .shaping(Shaping::Advanced),
                    )
                    .padding(padding::horizontal(12.0))
                    .center_y(Length::Fill),
                )
                .height(34.0)
                .style(toolbar_pill_button_style(theme_style, false))
                .on_release_with(Some(|| LayoutEvent::CloseSubPanel.into())),
            );

        let mut list = Column::new().spacing(7.0).width(Length::Fill);
        let card_radius = theme_style.key_radius.min(10.0);
        for field in state.updatable_fields() {
            if !field.should_display(state) {
                continue;
            }
            let row_num = field_row_num(state, field);
            let height = (text_size + 5 * unit) * row_num;
            let row = Row::new()
                .width(Length::Fill)
                .align_y(Vertical::Center)
                .spacing(12.0)
                .push(
                    Container::new(
                        Text::new(field.name())
                            .size(text_size)
                            .color(theme_style.text)
                            .shaping(Shaping::Advanced)
                            .align_x(Horizontal::Left),
                    )
                    .width(Length::FillPortion(2))
                    .center_y(Length::Shrink),
                )
                .push(
                    Container::new(field_value_element(state, field, unit, text_size, height))
                        .width(Length::FillPortion(3))
                        .align_x(Horizontal::Right)
                        .center_y(Length::Shrink),
                );
            let card = Container::new(row)
                .width(Length::Fill)
                .padding(Padding::from([8.0, 12.0]))
                .style(move |_theme| ContainerStyle {
                    background: Some(
                        theme_style.function_key_background.scale_alpha(0.88).into(),
                    ),
                    border: border::rounded(card_radius)
                        .width(1.0)
                        .color(theme_style.border_color.scale_alpha(0.45)),
                    ..Default::default()
                });
            list = list.push(card);
        }

        Column::new()
            .width(Length::Fill)
            .height(Length::Fill)
            .spacing(8.0)
            .push(header)
            .push(
                Scrollable::with_direction(
                    Container::new(list)
                        .width(Length::Fill)
                        .padding(padding::right(6.0)),
                    Direction::Vertical(Scrollbar::new().width(4).scroller_width(4).spacing(2)),
                )
                .style(widget::scrollable_style)
                .height(Length::Fill),
            )
            .into()
    }
}

pub struct ToElementCommonParams<'a> {
    pub state: &'a dyn StateExtractor,
    pub window_id: Id,
}

trait ToElementFieldType {
    fn to_element<'a>(
        &'a self,
        field: &'a Field,
        state: &'a dyn StateExtractor,
        unit: KLength,
        text_size: KLength,
        height: KLength,
    ) -> Element<'a, Message>;

    fn row_num(&self, _state: &dyn StateExtractor) -> u32 {
        1
    }
}

impl<T> ToElementFieldType for EnumDesc<T>
where
    T: ToString + PartialEq + Clone,
{
    fn to_element<'a>(
        &'a self,
        _field: &'a Field,
        state: &'a dyn StateExtractor,
        _unit: KLength,
        text_size: KLength,
        _height: KLength,
    ) -> Element<'a, Message> {
        if self.is_enabled(state) {
            PickList::new(self.variants(), self.cur_value(state), |selected| {
                self.on_selected(state, selected)
            })
            .style(pick_list_transparent_style(state))
            .all_size(text_size)
            .into()
        } else {
            Text::new(
                self.cur_value(state)
                    .map(|t| t.to_string())
                    .unwrap_or_default(),
            )
            .size(text_size)
            .shaping(Shaping::Advanced)
            .into()
        }
    }
}

impl<T> ToElementFieldType for OwnedEnumDesc<T>
where
    T: ToString + PartialEq + Clone,
{
    fn to_element<'a>(
        &'a self,
        _field: &'a Field,
        state: &'a dyn StateExtractor,
        _unit: KLength,
        text_size: KLength,
        _height: KLength,
    ) -> Element<'a, Message> {
        if self.is_enabled(state) {
            PickList::new(self.variants(), self.cur_value(state), |selected| {
                self.on_selected(state, selected)
            })
            .style(pick_list_transparent_style(state))
            .all_size(text_size)
            .into()
        } else {
            Text::new(
                self.cur_value(state)
                    .map(|t| t.to_string())
                    .unwrap_or_default(),
            )
            .size(text_size)
            .shaping(Shaping::Advanced)
            .into()
        }
    }
}

impl<T> ToElementFieldType for DynamicEnumDesc<T>
where
    T: ToString + PartialEq + Clone,
{
    fn to_element<'a>(
        &'a self,
        _field: &'a Field,
        state: &'a dyn StateExtractor,
        _unit: KLength,
        text_size: KLength,
        _height: KLength,
    ) -> Element<'a, Message> {
        let (variants, selected) = self.variants_and_selected(state);
        if self.is_enabled(state) {
            PickList::new(variants, selected, |selected| {
                self.on_selected(state, selected)
            })
            .style(pick_list_transparent_style(state))
            .all_size(text_size)
            .into()
        } else {
            Text::new(selected.map(|s| s.to_string()).unwrap_or_default())
                .size(text_size)
                .shaping(Shaping::Advanced)
                .into()
        }
    }
}

impl<T> ToElementFieldType for StepDesc<T>
where
    T: ToString,
{
    fn to_element<'a>(
        &'a self,
        _field: &'a Field,
        state: &'a dyn StateExtractor,
        _unit: KLength,
        text_size: KLength,
        _height: KLength,
    ) -> Element<'a, Message> {
        let cur_value = self.cur_value(state);
        Row::new()
            .align_y(Vertical::Center)
            .spacing(text_size)
            .push(
                ExtButton::new(Text::new("-").size(text_size))
                    .style(ext_button_transparent_style(state))
                    .on_release_with(
                        self.on_decreased(state)
                            .map(|message| move || message.clone()),
                    ),
            )
            .push(Text::new(cur_value.to_string()).size(text_size))
            .push(
                ExtButton::new(Text::new("+").size(text_size))
                    .style(ext_button_transparent_style(state))
                    .on_release_with(
                        self.on_increased(state)
                            .map(|message| move || message.clone()),
                    ),
            )
            .into()
    }
}

impl<T> ToElementFieldType for RangeDesc<T>
where
    T: 'static + Copy + From<u8> + PartialOrd + Into<f64> + FromPrimitive + Display + FromStr,
{
    fn to_element<'a>(
        &'a self,
        field: &'a Field,
        state: &'a dyn StateExtractor,
        _unit: KLength,
        text_size: KLength,
        _height: KLength,
    ) -> Element<'a, Message> {
        let cur_value = self.cur_value(field, state);
        let padding = DEFAULT_PADDING;
        let mut column = Column::new().push(
            Container::new(
                Text::new(self.format(state, cur_value))
                    .size(text_size)
                    .shaping(Shaping::Advanced),
            )
            .align_y(Vertical::Center)
            .align_x(Horizontal::Center)
            .padding(padding)
            .style(container_with_border_transparent_style(state)),
        );
        if self.is_enabled(state) {
            let init_value = self.init_value(state);
            let min_value = self.min_value(state);
            let max_value = self.max_value(state);
            let step = self.step(state);
            let key = field.id();
            let slider = Slider::new(min_value..=max_value, cur_value, move |v| {
                if self.check(state, v) {
                    Message::from(UpdateConfigEvent::ChangeTempText {
                        key: key.to_string(),
                        init_value: init_value.to_string(),
                        value: v.to_string(),
                    })
                } else {
                    KeyboardNotification::Error(Arc::new(anyhow::anyhow!(
                        r#"Invalid value for option["{}"]: {}"#,
                        key,
                        v
                    )))
                    .into()
                }
            })
            .step(step)
            .height(text_size)
            .style(widget::slider_style_cb(text_size))
            .on_release(Message::from(UpdateConfigEvent::SubmitTempText {
                key: key.to_string(),
                init_value: init_value.to_string(),
                producer: self.on_changed_cb(),
            }));
            let mut slider_row = Row::new().spacing(text_size / 2).align_y(Vertical::Center);
            slider_row = slider_row.push(
                Text::new(self.format(state, min_value))
                    .size(text_size / 2)
                    .shaping(Shaping::Advanced),
            );
            slider_row = slider_row.push(slider);
            slider_row = slider_row.push(
                Text::new(self.format(state, max_value))
                    .size(text_size / 2)
                    .shaping(Shaping::Advanced),
            );
            column = column.push(
                Container::new(slider_row)
                    .align_y(Vertical::Center)
                    .align_x(Horizontal::Center)
                    .padding(padding),
            );
        }
        column.into()
    }

    fn row_num(&self, state: &dyn StateExtractor) -> u32 {
        if self.is_enabled(state) { 2 } else { 1 }
    }
}

impl ToElementFieldType for TextDesc {
    fn to_element<'a>(
        &'a self,
        field: &'a Field,
        state: &'a dyn StateExtractor,
        _unit: KLength,
        text_size: KLength,
        _height: KLength,
    ) -> Element<'a, Message> {
        TextInput::new(
            &self.placeholder(field, state).unwrap_or_default(),
            &self.cur_value(field, state).unwrap_or_default(),
        )
        .on_input_maybe(self.on_input_maybe(field, state))
        .on_paste_maybe(self.on_paste_maybe(field, state))
        .on_submit_maybe(self.on_submit_maybe(field, state))
        .width(text_size * 20)
        .size(text_size)
        .style(|theme: &Theme, status| {
            let mut style =
                TextInputCatalog::style(theme, &<Theme as TextInputCatalog>::default(), status);
            style.background = state.adjust_secondary_background(style.background);
            style
        })
        .into()
    }
}

impl ToElementFieldType for BoolDesc {
    fn to_element<'a>(
        &'a self,
        _field: &'a Field,
        state: &'a dyn StateExtractor,
        _unit: KLength,
        text_size: KLength,
        _height: KLength,
    ) -> Element<'a, Message> {
        let cur_value = self.cur_value(state);
        let mut toggler = Toggler::new(cur_value)
            .size(text_size)
            .style(widget::toggler_style);
        if self.is_enabled(state) {
            toggler = toggler.on_toggle(|value| self.on_changed(state, value))
        }
        toggler.into()
    }
}

impl<T> ToElementFieldType for MultiSelectionDesc<T>
where
    T: ToString + Debug + Clone + Eq,
{
    fn to_element<'a>(
        &'a self,
        _field: &'a Field,
        state: &'a dyn StateExtractor,
        unit: KLength,
        text_size: KLength,
        height: KLength,
    ) -> Element<'a, Message> {
        let variants = self.variants(state);
        let selecteds = self.selecteds(state);
        let create_movable_list = move || {
            let mut movable_list = MovableList::new()
                .spacing(text_size / 2.)
                .item_padding(Padding::new(unit.0).horizontal(text_size))
                .remove_button_size(((text_size + unit).0, (text_size + unit).0))
                .remove_button_text_size(text_size);
            for selected in selecteds.clone() {
                let ValueAndDescription { value, .. } = selected;
                movable_list =
                    movable_list.push(value.clone(), Text::new(value.to_string()).size(text_size));
            }
            movable_list
        };
        let height = height / self.row_num(state);
        let mut list = AdvancedMovableList::new(
            create_movable_list,
            Rc::new(move |movable_list, _scrollable_id, horizontal| {
                let direction = if horizontal {
                    Direction::Horizontal(
                        Scrollbar::new().width(unit).scroller_width(unit).spacing(2),
                    )
                } else {
                    Direction::Vertical(
                        Scrollbar::new().width(unit).scroller_width(unit).spacing(2),
                    )
                };
                Ok(Scrollable::with_direction(movable_list, direction)
                    .style(widget::scrollable_style))
            }),
        )
        .class(
            AdvancedMovableListStyleFns::default()
                .replace_lv1_button_style_fn_with(|f| {
                    transparent_cloneable_button_style_fn(state, f)
                })
                .replace_lv2_add_button_style_fn_with(|f| {
                    transparent_cloneable_button_style_fn(state, f)
                })
                .replace_lv2_done_button_style_fn_with(|f| {
                    transparent_cloneable_button_style_fn(state, f)
                })
                .replace_lv2_cancel_button_style_fn_with(|f| {
                    transparent_cloneable_button_style_fn(state, f)
                }),
        )
        .movable_list_height(height.0)
        .control_row_spacing(unit)
        .control_row_text_size(text_size)
        .control_row_button_padding(Padding::new(unit.0))
        .control_row_height(height.0)
        .variants(variants.clone().into_iter().map(|v| v.value).collect())
        .id_to_element(move |id| Text::new(id.to_string()).size(text_size).into())
        .text_to_id(move |s| {
            for variant in &variants {
                if variant.value.to_string() == *s {
                    return Some(variant.value.clone());
                }
            }
            None
        });
        if self.is_enabled(state) {
            list = list.on_done(|ids| {
                let mut variants = self.variants(state);
                tracing::debug!("New order: {ids:?}");
                let mut len = 0;
                // reorder selections by ids
                for id in ids {
                    if len >= variants.len() {
                        break;
                    }
                    if variants[len].value == *id {
                        len += 1;
                        continue;
                    }
                    let Some(pos) = variants[len + 1..].iter().position(|v| v.value == *id) else {
                        tracing::warn!("[MultiSelectionDesc] {id:?} not found");
                        continue;
                    };
                    variants.swap(len, pos + len + 1);
                    len += 1;
                }
                variants.truncate(len);
                self.on_changed(state, &variants)
            });
        }
        list.into()
    }

    fn row_num(&self, state: &dyn StateExtractor) -> u32 {
        if self.is_enabled(state) { 2 } else { 1 }
    }
}

fn svg_toolbar_btn<'a, Message: 'a>(
    kind: IconKind,
    icon_size: f32,
    width: f32,
    theme_style: ThemeStyle,
    active: bool,
) -> ExtButton<'a, Message, ButtonDummyCb<Message>, ButtonDummyCb<Message>> {
    ExtButton::new(
        Container::new(icon(kind, icon_size))
            .center_x(Length::Fill)
            .center_y(Length::Fill),
    )
    .width(width)
    .height(Length::Fill)
    .style(toolbar_icon_button_style(theme_style, active))
    .padding(0)
}

fn estimate_text_width(text: &str, font_size: f32) -> f32 {
    let mut text_width = 0.0_f32;
    for ch in text.chars() {
        if ch.is_ascii() {
            text_width += font_size * 0.65;
        } else {
            text_width += font_size * 1.1;
        }
    }
    text_width
}

fn estimate_candidate_width(candidate: &[(String, Option<Font>)], font_size: f32) -> f32 {
    let mut text_width = 0.0_f32;
    for (part, _) in candidate {
        text_width += estimate_text_width(part, font_size);
    }
    (text_width + 28.0).max(44.0)
}

fn build_preedit_pill<'b>(
    before: &'b str,
    after: &'b str,
    show_caret: bool,
    font: Font,
    font_size: f32,
    height: f32,
    theme_style: ThemeStyle,
) -> Element<'b, Message> {
    let mut content = Row::new().align_y(Vertical::Center).spacing(1.0);
    if !before.is_empty() {
        content = content.push(
            Text::new(before)
                .font(font)
                .shaping(Shaping::Advanced)
                .size(font_size)
                .color(theme_style.preedit_text),
        );
    }
    if show_caret {
        let accent = theme_style.accent;
        content = content.push(
            Container::new(Space::new().width(1.6).height(font_size * 0.92)).style(move |_theme| {
                ContainerStyle {
                    background: Some(accent.into()),
                    border: border::rounded(1.0),
                    ..Default::default()
                }
            }),
        );
    }
    if !after.is_empty() {
        content = content.push(
            Text::new(after)
                .font(font)
                .shaping(Shaping::Advanced)
                .size(font_size)
                .color(theme_style.preedit_text.scale_alpha(0.85)),
        );
    }

    let radius = theme_style.key_radius.min(10.0);
    Container::new(content)
        .height(height)
        .padding(padding::horizontal(10.0))
        .center_y(height)
        .style(move |_theme| ContainerStyle {
            background: Some(theme_style.preedit_background.into()),
            border: border::rounded(radius)
                .width(1.0)
                .color(theme_style.accent.scale_alpha(0.42)),
            ..Default::default()
        })
        .into()
}

fn candidate_pill_btn<'a>(
    candidate: &'a Vec<(String, Option<Font>)>,
    font: Font,
    font_size: KLength,
    height: f32,
    is_primary: bool,
    theme_style: ThemeStyle,
) -> ExtButton<'a, Message, ButtonDummyCb<Message>, ButtonDummyCb<Message>> {
    let mut texts = Row::new().align_y(Vertical::Center);
    for chars in candidate {
        texts = texts.push(
            Text::new(&chars.0)
                .font(chars.1.unwrap_or(font))
                .shaping(Shaping::Advanced)
                .size(font_size)
                .align_x(Horizontal::Center)
                .align_y(Vertical::Center),
        );
    }
    ExtButton::new(
        Container::new(texts)
            .center_y(height)
            .padding(padding::horizontal(14.0)),
    )
    .width(Length::Shrink)
    .height(height)
    .style(candidate_item_button_style(theme_style, is_primary))
    .padding(0)
}

pub fn indicator_btn<'a, Message>(width: KLength) -> Button<'a, Message>
where
    Message: 'a,
{
    let icon = include_bytes!("../../assets/icons/fcitx5-osk.svg");
    let svg = Svg::new(SvgHandle::from_memory(icon)).width(width);
    Button::new(svg)
        .width(width)
        .style(|_, _| ButtonStyle::default().with_background(Color::TRANSPARENT))
        .padding(0)
}

fn field_value_element<'a>(
    state: &'a dyn StateExtractor,
    field: &'a Field,
    unit: KLength,
    text_size: KLength,
    height: KLength,
) -> Element<'a, Message> {
    match field.typ() {
        FieldType::StepU32(desc) => desc.to_element(field, state, unit, text_size, height),
        FieldType::RangeF32(desc) => desc.to_element(field, state, unit, text_size, height),
        FieldType::OwnedEnumPlacement(desc) => {
            desc.to_element(field, state, unit, text_size, height)
        }
        FieldType::OwnedEnumIndicatorDisplay(desc) => {
            desc.to_element(field, state, unit, text_size, height)
        }
        FieldType::OwnedEnumQuickActionBarState(desc) => {
            desc.to_element(field, state, unit, text_size, height)
        }
        FieldType::EnumString(desc) => desc.to_element(field, state, unit, text_size, height),
        FieldType::DynamicEnumString(desc) => {
            desc.to_element(field, state, unit, text_size, height)
        }
        FieldType::Text(desc) => desc.to_element(field, state, unit, text_size, height),
        FieldType::Bool(desc) => desc.to_element(field, state, unit, text_size, height),
        FieldType::MultiSelectionString(desc) => {
            desc.to_element(field, state, unit, text_size, height)
        }
    }
}

fn field_row_num<'a>(state: &'a dyn StateExtractor, field: &'a Field) -> u32 {
    match field.typ() {
        FieldType::StepU32(desc) => desc.row_num(state),
        FieldType::RangeF32(desc) => desc.row_num(state),
        FieldType::OwnedEnumPlacement(desc) => desc.row_num(state),
        FieldType::OwnedEnumIndicatorDisplay(desc) => desc.row_num(state),
        FieldType::OwnedEnumQuickActionBarState(desc) => desc.row_num(state),
        FieldType::EnumString(desc) => desc.row_num(state),
        FieldType::DynamicEnumString(desc) => desc.row_num(state),
        FieldType::Text(desc) => desc.row_num(state),
        FieldType::Bool(desc) => desc.row_num(state),
        FieldType::MultiSelectionString(desc) => desc.row_num(state),
    }
}

fn custom_action_button<'a, Message: 'a>(
    text: &'a str,
    font: Option<Font>,
    font_size: KLength,
    shaping: Option<Shaping>,
) -> ExtButton<'a, Message, ButtonDummyCb<Message>, ButtonDummyCb<Message>> {
    ExtButton::new(
        Container::new(
            Text::new(text)
                .font_maybe(font)
                .size(font_size)
                .shaping(shaping.unwrap_or_default()),
        )
        .center_y(Length::Fill),
    )
    .padding(DEFAULT_PADDING.vertical(0))
}

fn pick_list_transparent_style<'a>(
    state: &'a dyn StateExtractor,
) -> impl Fn(&Theme, PickListStatus) -> PickListStyle + 'a {
    let theme_style = *state.theme_style();
    move |theme, status| {
        let mut style =
            PickListCatalog::style(theme, &<Theme as PickListCatalog>::default(), status);
        style.background = state.adjust_secondary_background(theme_style.key_background.into());
        style.text_color = theme_style.text;
        style.placeholder_color = theme_style.secondary_text;
        style.handle_color = theme_style.secondary_text;
        style.border = border::rounded(8.0).width(1.0).color(match status {
            PickListStatus::Hovered | PickListStatus::Opened { .. } => {
                theme_style.accent.scale_alpha(0.6)
            }
            _ => theme_style.border_color.scale_alpha(0.7),
        });
        style
    }
}

fn ext_button_transparent_style<'a>(
    state: &'a dyn StateExtractor,
) -> impl Fn(&Theme, ButtonStatus) -> ButtonStyle + 'a {
    |theme, status| {
        let mut style = ButtonCatalog::style(
            theme,
            &<Theme as ExtButtonCatalog>::custom_default(),
            status,
        );
        if let Some(background) = &mut style.background {
            *background = state.adjust_secondary_background(*background);
        }
        style
    }
}

fn container_transparent_style<'a>(
    state: &'a dyn StateExtractor,
) -> impl Fn(&Theme) -> ContainerStyle + 'a {
    |theme| ContainerStyle {
        background: Some(
            state
                .adjust_secondary_background(theme.extended_palette().background.weak.color.into()),
        ),
        ..Default::default()
    }
}

fn container_with_border_transparent_style<'a>(
    state: &'a dyn StateExtractor,
) -> impl Fn(&Theme) -> ContainerStyle + 'a {
    |theme| {
        let background = theme.extended_palette().background;
        ContainerStyle {
            background: Some(state.adjust_secondary_background(background.weak.color.into())),
            border: border::width(1).color(background.strong.color),
            ..Default::default()
        }
    }
}

fn transparent_cloneable_button_style_fn<'a>(
    state: &'a dyn StateExtractor,
    f: CloneableButtonStyleFn<'a, Theme>,
) -> CloneableButtonStyleFn<'a, Theme> {
    Rc::new(move |theme, status| {
        let mut style = f(theme, status);
        if let Some(background) = &mut style.background {
            *background = state.adjust_secondary_background(*background);
        }
        style
    })
}
