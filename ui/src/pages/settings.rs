use chrono::{Local, TimeZone};
use common::BillingPeriod;
use iced::{
    Alignment, Element, Length,
    widget::{Button, Column, Container, Row, Scrollable, Text, button, pick_list, text_input},
};

use crate::{
    message::Message,
    styles::{
        button::ButtonStyle,
        container::ContainerStyle,
        style_constants::{
            FONT_BOLD, FONT_SIZE_BODY, FONT_SIZE_HEADER, FONT_SIZE_SUBTITLE, PADDING_MEDIUM, PADDING_XLARGE,
            SPACING_LARGE,
        },
        text::TextStyle,
    },
    themes::AppTheme,
    translations::{
        billing_description, billing_end_date, billing_period_summary, billing_start_date, billing_title,
        custom_carbon_invalid, custom_carbon_placeholder, edit_newest_period, household_units, latest_periods,
        modal_close, save_billing_period, settings_carbon_intensity, settings_general, settings_language,
        settings_theme, settings_title, unknown_date,
    },
    types::{AppLanguage, CarbonIntensity, ElectricityCost},
};

/// Settings modal for theme, language, carbon intensity, and electricity cost.
pub struct SettingsPage {}

impl SettingsPage {
    pub fn new() -> Self {
        Self {}
    }

    pub fn view<'a>(
        &'a self,
        theme: AppTheme,
        language: AppLanguage,
        carbon_intensity: CarbonIntensity,
        custom_carbon_input: &'a str,
        _electricity_cost: ElectricityCost,
        _custom_kwh_cost_input: &'a str,
        household_units_input: &'a str,
        billing_start_date_input: &'a str,
        billing_end_date_input: &'a str,
        billing_periods: &'a [BillingPeriod],
        billing_error: Option<&'a str>,
    ) -> Element<'a, Message, AppTheme> {
        let title = Text::new(settings_title(language))
            .size(FONT_SIZE_HEADER)
            .font(FONT_BOLD)
            .width(Length::Fill);

        let subtitle = Text::new(settings_general(language))
            .size(FONT_SIZE_SUBTITLE)
            .class(TextStyle::Muted);

        let theme_row = settings_row(
            settings_theme(language),
            pick_list(AppTheme::all(), Some(theme), Message::ChangeTheme)
                .width(Length::FillPortion(3))
                .padding(PADDING_MEDIUM)
                .into(),
        );

        let language_row = settings_row(
            settings_language(language),
            pick_list(AppLanguage::all(), Some(language), Message::ChangeLanguage)
                .width(Length::FillPortion(3))
                .padding(PADDING_MEDIUM)
                .into(),
        );

        let carbon_row = carbon_intensity_row(language, carbon_intensity, custom_carbon_input);
        let billing = billing_section(
            language,
            household_units_input,
            billing_start_date_input,
            billing_end_date_input,
            billing_periods,
            billing_error,
        );

        let close_button: Button<'_, Message, AppTheme> = button(Text::new(modal_close(language)).size(FONT_SIZE_BODY))
            .class(ButtonStyle::Standard)
            .on_press(Message::CloseSettings);

        let top_row = Row::new()
            .spacing(SPACING_LARGE)
            .align_y(Alignment::Center)
            .push(title)
            .push(close_button);

        let content = Column::new()
            .spacing(SPACING_LARGE)
            .align_x(Alignment::Start)
            .push(top_row)
            .push(subtitle)
            .push(theme_row)
            .push(language_row)
            .push(carbon_row)
            .push(billing);

        Container::new(Scrollable::new(content).height(Length::Shrink))
            .width(Length::Fixed(520.0))
            .max_height(720.0)
            .padding(PADDING_XLARGE)
            .class(ContainerStyle::ModalCard)
            .into()
    }
}

fn billing_section<'a>(
    language: AppLanguage,
    household_units_input: &'a str,
    billing_start_date_input: &'a str,
    billing_end_date_input: &'a str,
    billing_periods: &'a [BillingPeriod],
    billing_error: Option<&'a str>,
) -> Element<'a, Message, AppTheme> {
    let mut section = Column::new()
        .spacing(8)
        .push(
            Text::new(billing_title(language))
                .size(FONT_SIZE_SUBTITLE)
                .font(FONT_BOLD),
        )
        .push(
            Text::new(billing_description(language))
                .size(FONT_SIZE_BODY)
                .class(TextStyle::Muted),
        )
        .push(
            text_input(household_units(language), household_units_input)
                .on_input(Message::HouseholdUnitsInput)
                .padding(PADDING_MEDIUM),
        )
        .push(
            Row::new()
                .spacing(8)
                .push(
                    text_input(billing_start_date(language), billing_start_date_input)
                        .on_input(Message::BillingStartDateInput)
                        .padding(PADDING_MEDIUM),
                )
                .push(
                    text_input(billing_end_date(language), billing_end_date_input)
                        .on_input(Message::BillingEndDateInput)
                        .padding(PADDING_MEDIUM),
                ),
        )
        .push(
            button(Text::new(save_billing_period(language)))
                .class(ButtonStyle::Standard)
                .on_press(Message::SaveBillingPeriod),
        );

    if let Some(error) = billing_error {
        section = section.push(Text::new(error).size(FONT_SIZE_BODY).class(TextStyle::Muted));
    }
    if !billing_periods.is_empty() {
        section = section
            .push(Text::new(latest_periods(language)).size(FONT_SIZE_BODY).font(FONT_BOLD))
            .push(
                button(Text::new(edit_newest_period(language)))
                    .class(ButtonStyle::Standard)
                    .on_press(Message::EditNewestBillingPeriod),
            );
        for period in billing_periods.iter().take(12) {
            let end_date = Local
                .timestamp_millis_opt(period.end_timestamp_ms)
                .single()
                .map(|date| date.format("%Y-%m-%d").to_string())
                .unwrap_or_else(|| unknown_date(language).to_string());
            section = section.push(
                Text::new(billing_period_summary(
                    language,
                    &end_date,
                    period.household_kwh,
                    period.pc_kwh,
                    period.pc_cost_lkr,
                ))
                .size(FONT_SIZE_BODY),
            );
        }
    }
    section.into()
}

/// Renders a label + single widget row, consistent with all settings rows.
fn settings_row<'a>(label: &'a str, control: Element<'a, Message, AppTheme>) -> Element<'a, Message, AppTheme> {
    Row::new()
        .spacing(SPACING_LARGE)
        .align_y(Alignment::Center)
        .push(Text::new(label).size(FONT_SIZE_BODY).width(Length::FillPortion(2)))
        .push(control)
        .into()
}

fn carbon_intensity_row<'a>(
    language: AppLanguage,
    carbon_intensity: CarbonIntensity,
    custom_carbon_input: &'a str,
) -> Element<'a, Message, AppTheme> {
    let custom_valid = custom_carbon_input.parse::<f64>().ok().filter(|&v| v > 0.0).is_some();

    let picker = pick_list(
        CarbonIntensity::PRESETS.to_vec(),
        Some(carbon_intensity),
        Message::ChangeCarbonIntensity,
    )
    .width(Length::FillPortion(3))
    .padding(PADDING_MEDIUM);

    let right_col: Element<'_, Message, AppTheme> = if carbon_intensity.is_custom() {
        let input = text_input(custom_carbon_placeholder(language), custom_carbon_input)
            .on_input(Message::CustomCarbonInput)
            .width(Length::FillPortion(3))
            .padding(PADDING_MEDIUM);
        let mut col = Column::new()
            .width(Length::FillPortion(3))
            .spacing(4)
            .push(picker)
            .push(input);
        if !custom_carbon_input.is_empty() && !custom_valid {
            col = col.push(
                Text::new(custom_carbon_invalid(language))
                    .size(FONT_SIZE_BODY)
                    .class(TextStyle::Muted),
            );
        }
        col.into()
    } else {
        picker.into()
    };

    Row::new()
        .spacing(SPACING_LARGE)
        .align_y(Alignment::Start)
        .push(
            Text::new(settings_carbon_intensity(language))
                .size(FONT_SIZE_BODY)
                .width(Length::FillPortion(2)),
        )
        .push(right_col)
        .into()
}
