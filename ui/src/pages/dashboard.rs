use std::collections::HashMap;

use common::{AllTimeData, DatabaseEntry, ProcessData, TotalData};
use iced::{
    Alignment, Element, Length, Padding, Size,
    alignment::{Horizontal, Vertical},
    widget::{Column, Container, Row, Scrollable, Text, button, responsive, rule},
};

use crate::{
    components::{helpers::no_data_placeholder, sensor_state::SensorState},
    message::Message,
    styles::{
        button::ButtonStyle,
        container::ContainerStyle,
        scrollable::ScrollableStyle,
        style_constants::{
            FONT_BOLD, FONT_SIZE_BODY, FONT_SIZE_LARGE, FONT_SIZE_SUBTITLE, FONT_SIZE_TITLE, PADDING_LARGE,
            PADDING_MEDIUM, SPACING_LARGE, SPACING_SMALL,
        },
        text::TextStyle,
    },
    themes::AppTheme,
    translations::{
        all_time, current_power_consumption, electricity_bill, emissions, enter_latest_bill, recorded_pc_kwh,
        zero_carbon_intensity_warning,
    },
    types::{AppLanguage, CarbonIntensity},
};

/// Dashboard page showing total power, charts, and process summary.
pub struct DashboardPage;

impl DashboardPage {
    pub fn view<'a>(
        &'a self,
        sensors: &'a HashMap<String, SensorState>,
        all_time_data: &'a AllTimeData,
        language: AppLanguage,
        carbon_intensity: CarbonIntensity,
        current_period_cost_lkr: f64,
        current_period_pc_kwh: f64,
        billing_reminder_due: bool,
    ) -> Element<'a, Message, AppTheme> {
        responsive(move |size| {
            let columns = dashboard_columns(size.width);
            let card_count = sensors.len().max(1);
            let rows = card_count.div_ceil(columns);
            let chart_height = dashboard_chart_height(size, rows);
            let grid = self.view_sensor_grid(sensors, columns, chart_height, language);
            Column::new()
                .spacing(SPACING_LARGE)
                .padding(Padding::from(PADDING_LARGE))
                .width(Length::Fill)
                .height(Length::Fill)
                .push(self.view_power_summary(
                    sensors,
                    all_time_data,
                    language,
                    carbon_intensity,
                    current_period_cost_lkr,
                    current_period_pc_kwh,
                    billing_reminder_due,
                ))
                .push(
                    Scrollable::new(grid)
                        .width(Length::Fill)
                        .height(Length::Fill)
                        .class(ScrollableStyle::Standard),
                )
                .into()
        })
        .into()
    }

    fn view_power_summary<'a>(
        &'a self,
        sensors: &'a HashMap<String, SensorState>,
        all_time_data: &'a AllTimeData,
        language: AppLanguage,
        carbon_intensity: CarbonIntensity,
        current_period_cost_lkr: f64,
        current_period_pc_kwh: f64,
        billing_reminder_due: bool,
    ) -> Element<'a, Message, AppTheme> {
        let power_value = format!(
            "{:.1}",
            sensors
                .get(TotalData::table_name_static())
                .and_then(|c| c.get_latest_reading())
                .and_then(|data| data.total_energy())
                .map(|energy| energy.as_watts_for_seconds(1.0))
                .unwrap_or(0.0)
        );

        let main = Column::new()
            .width(Length::FillPortion(1))
            .spacing(SPACING_SMALL)
            .align_x(Alignment::Center)
            .push(
                Text::new(current_power_consumption(language))
                    .size(FONT_SIZE_SUBTITLE)
                    .font(FONT_BOLD)
                    .class(TextStyle::Subtitle),
            )
            .push(
                Row::new()
                    .align_y(Alignment::End)
                    .spacing(4)
                    .push(
                        Text::new(power_value)
                            .size(FONT_SIZE_LARGE)
                            .font(FONT_BOLD)
                            .class(TextStyle::Primary),
                    )
                    .push(Text::new("W").size(FONT_SIZE_TITLE).class(TextStyle::Muted)),
            );

        let total_energy_wh = all_time_data
            .components
            .get(TotalData::table_name_static())
            .copied()
            .map(|energy| energy.as_watt_hours())
            .unwrap_or(0.0);

        let carbon_grams = wh_to_co2_grams(total_energy_wh, carbon_intensity.g_per_kwh);
        let help_button = button(Text::new("?").size(FONT_SIZE_BODY).font(FONT_BOLD))
            .class(ButtonStyle::InfoHelp)
            .on_press(Message::OpenInfoModal("carbon_emissions".to_string()))
            .padding(Padding::from([2, 8]));

        let mut metrics_left = Column::new()
            .spacing(SPACING_SMALL)
            .align_x(Alignment::Center)
            .push(
                Row::new()
                    .push(metric_tile(
                        all_time(language),
                        format_wh(total_energy_wh),
                        "Wh",
                        TextStyle::Secondary,
                    ))
                    // space for help button alignment
                    .push(Text::new(" ").size(FONT_SIZE_BODY).width(Length::Fixed(24.0))),
            )
            .push(
                Row::new()
                    .push(metric_tile(
                        emissions(language),
                        format_grams(carbon_grams),
                        "g CO₂",
                        TextStyle::Tertiary,
                    ))
                    .align_y(Alignment::Center)
                    .push(help_button),
            );

        if carbon_intensity.g_per_kwh == 0.0 {
            metrics_left = metrics_left.push(
                Text::new(zero_carbon_intensity_warning(language))
                    .size(FONT_SIZE_BODY)
                    .align_x(Alignment::Center)
                    .class(TextStyle::Tertiary),
            );
        }

        let mut bill_col = Column::new()
            .spacing(SPACING_SMALL)
            .align_x(Alignment::Center)
            .push(metric_tile(
                electricity_bill(language),
                format!("{:.2}", current_period_cost_lkr.max(0.0)),
                "Rs.",
                TextStyle::Primary,
            ))
            .push(
                Text::new(recorded_pc_kwh(language, current_period_pc_kwh.max(0.0)))
                    .size(FONT_SIZE_BODY)
                    .class(TextStyle::Muted),
            );
        if billing_reminder_due {
            bill_col = bill_col.push(
                button(Text::new(enter_latest_bill(language)).size(FONT_SIZE_BODY))
                    .class(ButtonStyle::Standard)
                    .on_press(Message::OpenSettings),
            );
        }

        let side = Row::new()
            .width(Length::FillPortion(1))
            .align_y(Alignment::Center)
            .spacing(SPACING_SMALL)
            .push(metrics_left.width(Length::FillPortion(1)))
            .push(bill_col.width(Length::FillPortion(1)));

        let content = Row::new()
            .width(Length::Fill)
            .align_y(Alignment::Center)
            .push(main)
            .push(rule::vertical(1))
            .push(side);

        Container::new(content)
            .width(Length::Fill)
            .height(Length::Shrink)
            .padding(Padding::from(PADDING_MEDIUM))
            .class(ContainerStyle::PowerCard)
            .into()
    }

    fn view_sensor_grid<'a>(
        &'a self,
        sensors: &'a HashMap<String, SensorState>,
        columns: usize,
        chart_height: f32,
        language: AppLanguage,
    ) -> Element<'a, Message, AppTheme> {
        let mut ordered: Vec<(&String, &SensorState)> = sensors.iter().collect();
        ordered.sort_by_key(|(name, _)| sensor_priority(name));

        let mut grid = Column::new().spacing(SPACING_LARGE).width(Length::Fill);
        let mut row = Row::new().spacing(SPACING_LARGE).width(Length::Fill);
        let mut in_row = 0usize;
        for (_, sensor) in ordered {
            row = row.push(
                Container::new(sensor.sensor_visual_card(None, chart_height, true)).width(Length::FillPortion(1)),
            );
            in_row += 1;
            if in_row == columns {
                grid = grid.push(row);
                row = Row::new().spacing(SPACING_LARGE).width(Length::Fill);
                in_row = 0;
            }
        }
        if in_row > 0 {
            for _ in in_row..columns {
                row = row.push(Container::new(Text::new("")).width(Length::FillPortion(1)));
            }
            grid = grid.push(row);
        }
        if sensors.is_empty() {
            grid = grid.push(no_data_placeholder(language));
        }
        grid.into()
    }
}

fn sensor_priority(name: &str) -> usize {
    let lower = name.to_lowercase();
    if name == TotalData::table_name_static() {
        0
    } else if name == ProcessData::table_name_static() {
        1
    } else if lower.contains("cpu") {
        2
    } else if lower.contains("gpu") {
        3
    } else if lower.contains("ram") {
        4
    } else if lower.contains("disk") {
        5
    } else if lower.contains("network") {
        6
    } else {
        7
    }
}

pub(crate) fn dashboard_columns(width: f32) -> usize {
    if width >= 2200.0 {
        4
    } else if width >= 1400.0 {
        3
    } else if width >= 900.0 {
        2
    } else {
        1
    }
}

pub(crate) fn dashboard_chart_height(size: Size, rows: usize) -> f32 {
    let rows = rows.max(1) as f32;
    ((size.height - 180.0) / rows - 105.0).clamp(110.0, 220.0)
}

fn metric_tile<'a>(
    label: &'a str,
    value: String,
    unit: &'a str,
    value_style: TextStyle,
) -> Element<'a, Message, AppTheme> {
    let value_row = Row::new()
        .spacing(4)
        .align_y(Alignment::End)
        .push(
            Text::new(value)
                .size(FONT_SIZE_SUBTITLE)
                .font(FONT_BOLD)
                .class(value_style),
        )
        .push(Text::new(unit).size(FONT_SIZE_BODY).class(TextStyle::Muted));

    Container::new(
        Column::new()
            .padding(Padding::from(PADDING_MEDIUM))
            .spacing(2)
            .align_x(Alignment::Center)
            .push(
                Text::new(label)
                    .size(FONT_SIZE_BODY)
                    .font(FONT_BOLD)
                    .class(TextStyle::Subtitle),
            )
            .push(value_row),
    )
    .width(Length::Fill)
    .align_x(Horizontal::Center)
    .align_y(Vertical::Center)
    .into()
}

fn wh_to_co2_grams(energy_wh: f64, intensity_g_per_kwh: f64) -> f64 {
    (energy_wh / 1000.0) * intensity_g_per_kwh
}

fn format_wh(energy_wh: f64) -> String {
    format!("{:.1}", energy_wh.max(0.0))
}

fn format_grams(co2_grams: f64) -> String {
    format!("{:.1}", co2_grams.max(0.0))
}

#[cfg(test)]
mod layout_tests {
    use super::*;

    #[test]
    fn uses_expected_responsive_breakpoints() {
        assert_eq!(dashboard_columns(899.0), 1);
        assert_eq!(dashboard_columns(900.0), 2);
        assert_eq!(dashboard_columns(1400.0), 3);
        assert_eq!(dashboard_columns(2200.0), 4);
    }

    #[test]
    fn chart_height_stays_readable() {
        assert_eq!(dashboard_chart_height(Size::new(3440.0, 1440.0), 2), 220.0);
        assert_eq!(dashboard_chart_height(Size::new(1280.0, 500.0), 4), 110.0);
    }

    #[test]
    fn requested_windows_and_dpi_scales_hit_expected_grids() {
        assert_eq!(dashboard_columns(2560.0), 4);
        assert_eq!(dashboard_columns(2560.0 / 1.5), 3);
        assert_eq!(dashboard_columns(1920.0), 3);
        assert_eq!(dashboard_columns(1920.0 / 1.5), 2);
        assert_eq!(dashboard_columns(1280.0), 2);
        assert_eq!(dashboard_columns(1280.0 / 1.5), 1);
    }
}
