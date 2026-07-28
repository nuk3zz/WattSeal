use common::{CPUData, DatabaseEntry, DiskData, GPUData, MetricKind, NetworkData, ProcessData, RamData, TotalData};

use crate::types::{AppLanguage, TimeRange};

// Window title

pub fn app_name(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English | AppLanguage::Sinhala => "WattSeal",
    }
}

// Page titles

pub fn page_dashboard(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Dashboard",
        AppLanguage::Sinhala => "උපකරණ පුවරුව",
    }
}

pub fn page_info(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Info",
        AppLanguage::Sinhala => "තොරතුරු",
    }
}

// Settings page

pub fn settings_title(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Settings",
        AppLanguage::Sinhala => "සැකසුම්",
    }
}

pub fn settings_general(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "General",
        AppLanguage::Sinhala => "සාමාන්‍ය",
    }
}

pub fn settings_theme(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Theme",
        AppLanguage::Sinhala => "තේමාව",
    }
}

pub fn settings_language(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Language",
        AppLanguage::Sinhala => "භාෂාව",
    }
}

pub fn modal_close(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Close",
        AppLanguage::Sinhala => "වසන්න",
    }
}

// Dashboard

pub fn current_power_consumption(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Current power consumption",
        AppLanguage::Sinhala => "වත්මන් විදුලි පරිභෝජනය",
    }
}

pub fn database_migrating_title(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Preparing database",
        AppLanguage::Sinhala => "දත්ත සමුදාය සූදානම් කරමින්",
    }
}

pub fn database_migrating_description(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => {
            "WattSeal is waiting for the collector to finish migrating the database. Retrying every second…"
        }
        AppLanguage::Sinhala => "දත්ත සමුදා යාවත්කාලීනය සම්පූර්ණ වන තෙක් WattSeal රැඳී සිටී. සෑම තත්පරයකම නැවත උත්සාහ කරයි…",
    }
}

pub fn all_time(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "All Time",
        AppLanguage::Sinhala => "ආරම්භයේ සිට",
    }
}

pub fn total(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English | AppLanguage::Sinhala => "Total",
    }
}

pub fn emissions(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Emissions",
        AppLanguage::Sinhala => "විමෝචන",
    }
}

pub fn zero_carbon_intensity_warning(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "\u{26a0} Choose a real carbon intensity in the settings! \u{26a0}",
        AppLanguage::Sinhala => "\u{26a0} සැකසුම් තුළ නිවැරදි කාබන් තීව්‍රතාව තෝරන්න! \u{26a0}",
    }
}

// Info page

pub fn cpu(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English | AppLanguage::Sinhala => "CPU",
    }
}

pub fn processor_information(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Processor Information",
        AppLanguage::Sinhala => "ප්‍රොසෙසර තොරතුරු",
    }
}

pub fn model(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Model",
        AppLanguage::Sinhala => "මාදිලිය",
    }
}

pub fn cores(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Cores",
        AppLanguage::Sinhala => "මධ්‍ය",
    }
}

pub fn cores_and_threads(language: AppLanguage, physical: u16, logical: u16) -> String {
    match language {
        AppLanguage::English => format!("{} cores / {} threads", physical, logical),
        AppLanguage::Sinhala => format!("මධ්‍ය {} / ත්‍රෙඩ් {}", physical, logical),
    }
}

pub fn gpu(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English | AppLanguage::Sinhala => "GPU",
    }
}

pub fn graphics_information(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Graphics Information",
        AppLanguage::Sinhala => "ග්‍රැෆික් තොරතුරු",
    }
}

pub fn graphics_processor_n(language: AppLanguage, n: usize) -> String {
    match language {
        AppLanguage::English => format!("Graphics Processor {}", n),
        AppLanguage::Sinhala => format!("ග්‍රැෆික් ප්‍රොසෙසරය {}", n),
    }
}

pub fn memory(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Memory",
        AppLanguage::Sinhala => "මතකය",
    }
}

pub fn ram_information(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "RAM Information",
        AppLanguage::Sinhala => "RAM තොරතුරු",
    }
}

pub fn total_memory(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Total Memory",
        AppLanguage::Sinhala => "මුළු මතකය",
    }
}

pub fn swap(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English | AppLanguage::Sinhala => "Swap",
    }
}

pub fn system(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "System",
        AppLanguage::Sinhala => "පද්ධතිය",
    }
}

pub fn os_information(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "OS Information",
        AppLanguage::Sinhala => "මෙහෙයුම් පද්ධති තොරතුරු",
    }
}

pub fn operating_system(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Operating System",
        AppLanguage::Sinhala => "මෙහෙයුම් පද්ධතිය",
    }
}

pub fn hostname(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Hostname",
        AppLanguage::Sinhala => "පරිගණක නාමය",
    }
}

pub fn storage(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Storage",
        AppLanguage::Sinhala => "ගබඩාව",
    }
}

pub fn disk_information(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Disk Information",
        AppLanguage::Sinhala => "තැටි තොරතුරු",
    }
}

pub fn disk(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Disk",
        AppLanguage::Sinhala => "තැටිය",
    }
}

pub fn disk_n(language: AppLanguage, n: usize) -> String {
    match language {
        AppLanguage::English | AppLanguage::Sinhala => format!("{} {}", disk(language), n),
    }
}

pub fn space(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Space",
        AppLanguage::Sinhala => "ඉඩ",
    }
}

pub fn network(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Network",
        AppLanguage::Sinhala => "ජාලය",
    }
}

pub fn battery(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Battery",
        AppLanguage::Sinhala => "බැටරිය",
    }
}

pub fn battery_status(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Battery Status",
        AppLanguage::Sinhala => "බැටරි තත්ත්වය",
    }
}

pub fn process(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Processes",
        AppLanguage::Sinhala => "ක්‍රියාවලි",
    }
}

pub fn name(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Name",
        AppLanguage::Sinhala => "නම",
    }
}

pub fn capacity(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Capacity",
        AppLanguage::Sinhala => "ධාරිතාව",
    }
}

pub fn capacity_wh_cycles(language: AppLanguage, cap_wh: f32, cycles: u32) -> String {
    match language {
        AppLanguage::English => format!("{:.1} Wh ({} cycles)", cap_wh, cycles),
        AppLanguage::Sinhala => format!("{:.1} Wh ({} cycles)", cap_wh, cycles),
    }
}

pub fn capacity_wh_only(language: AppLanguage, cap_wh: f32) -> String {
    match language {
        AppLanguage::English => format!("{:.1} Wh", cap_wh),
        AppLanguage::Sinhala => format!("{:.1} Wh", cap_wh),
    }
}

pub fn na_with_cycles(language: AppLanguage, cycles: u32) -> String {
    match language {
        AppLanguage::English => format!("N/A ({} cycles)", cycles),
        AppLanguage::Sinhala => format!("N/A ({} cycles)", cycles),
    }
}

pub fn display(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Display",
        AppLanguage::Sinhala => "තිරය",
    }
}

pub fn screen_information(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Screen Information",
        AppLanguage::Sinhala => "තිර තොරතුරු",
    }
}

pub fn mode(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Mode",
        AppLanguage::Sinhala => "ආකාරය",
    }
}

pub fn primary_display(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Primary Display",
        AppLanguage::Sinhala => "ප්‍රධාන තිරය",
    }
}

pub fn secondary_display(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Secondary Display",
        AppLanguage::Sinhala => "ද්විතීයික තිරය",
    }
}

// General

pub fn na(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English | AppLanguage::Sinhala => "N/A",
    }
}

pub fn no_data_available(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "No data available",
        AppLanguage::Sinhala => "දත්ත නොමැත",
    }
}

// Charts

pub fn power_label(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Power:",
        AppLanguage::Sinhala => "බලය:",
    }
}

pub fn energy_label(language: AppLanguage) -> &'static str {
    energy(language)
}

/// Returns "Power:" or "Energy:" label depending on energy mode.
pub fn power_or_energy_label(language: AppLanguage, energy_mode: bool) -> &'static str {
    if energy_mode {
        energy_label(language)
    } else {
        power_label(language)
    }
}

pub fn tooltip_value(language: AppLanguage, value_text: &str) -> String {
    match language {
        AppLanguage::English => format!("Value: {}", value_text),
        AppLanguage::Sinhala => format!("අගය: {}", value_text),
    }
}

pub fn tooltip_time(language: AppLanguage, time_text: &str) -> String {
    match language {
        AppLanguage::English => format!("Time: {}", time_text),
        AppLanguage::Sinhala => format!("වේලාව: {}", time_text),
    }
}

// Process list

pub fn application(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English | AppLanguage::Sinhala => "Application",
    }
}

pub fn power(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Power",
        AppLanguage::Sinhala => "බලය",
    }
}

pub fn energy(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Energy",
        AppLanguage::Sinhala => "ශක්තිය",
    }
}

/// Returns "Power" or "Energy" depending on whether energy mode is active.
pub fn power_or_energy(language: AppLanguage, energy_mode: bool) -> &'static str {
    if energy_mode { energy(language) } else { power(language) }
}

/// Returns the label for the power/energy column header with unit.
pub fn power_or_energy_with_unit(language: AppLanguage, energy_mode: bool) -> String {
    if energy_mode {
        format!("{} (Wh)", energy(language))
    } else {
        format!("{} (W)", power(language))
    }
}

pub fn ram(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "RAM",
        AppLanguage::Sinhala => "RAM",
    }
}

pub fn disk_read(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Disk read",
        AppLanguage::Sinhala => "තැටි කියවීම",
    }
}

pub fn disk_write(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Disk write",
        AppLanguage::Sinhala => "තැටි ලිවීම",
    }
}

// Time ranges

pub fn last_minute(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Last Minute",
        AppLanguage::Sinhala => "අවසන් මිනිත්තුව",
    }
}

pub fn last_hour(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Last Hour",
        AppLanguage::Sinhala => "අවසන් පැය",
    }
}

pub fn last_24_hours(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Last 24 Hours",
        AppLanguage::Sinhala => "අවසන් පැය 24",
    }
}

pub fn last_week(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Last Week",
        AppLanguage::Sinhala => "අවසන් සතිය",
    }
}

pub fn last_month(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Last Month",
        AppLanguage::Sinhala => "අවසන් මාසය",
    }
}

pub fn last_year(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Last Year",
        AppLanguage::Sinhala => "අවසන් වසර",
    }
}

pub fn time_range_name(language: AppLanguage, range: &TimeRange) -> &'static str {
    match range {
        TimeRange::LastMinute => last_minute(language),
        TimeRange::LastHour => last_hour(language),
        TimeRange::Last24Hours => last_24_hours(language),
        TimeRange::LastWeek => last_week(language),
        TimeRange::LastMonth => last_month(language),
        TimeRange::LastYear => last_year(language),
    }
}

// Metrics

pub fn metric_power(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Power",
        AppLanguage::Sinhala => "බලය",
    }
}

pub fn metric_energy(language: AppLanguage) -> &'static str {
    energy(language)
}

pub fn metric_usage(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Usage",
        AppLanguage::Sinhala => "භාවිතය",
    }
}

pub fn metric_speed(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Speed",
        AppLanguage::Sinhala => "වේගය",
    }
}

pub fn metric_type_name(language: AppLanguage, metric: MetricKind) -> &'static str {
    match metric {
        MetricKind::Power => metric_power(language),
        MetricKind::Usage => metric_usage(language),
        MetricKind::Speed => metric_speed(language),
    }
}

// Labels

pub fn label_usage(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English | AppLanguage::Sinhala => metric_usage(language),
    }
}

pub fn label_read(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Read",
        AppLanguage::Sinhala => "කියවීම",
    }
}

pub fn label_write(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Write",
        AppLanguage::Sinhala => "ලිවීම",
    }
}

pub fn label_download(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Download",
        AppLanguage::Sinhala => "බාගැනීම",
    }
}

pub fn label_upload(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Upload",
        AppLanguage::Sinhala => "උඩුගත කිරීම",
    }
}

pub fn translate_label(language: AppLanguage, english_label: &str) -> &'static str {
    match english_label {
        "Power" => metric_power(language),
        "Usage" => label_usage(language),
        "Speed" => metric_speed(language),
        "Read" => label_read(language),
        "Write" => label_write(language),
        "Download" => label_download(language),
        "Upload" => label_upload(language),
        _ => match language {
            AppLanguage::English => "Unknown",
            AppLanguage::Sinhala => "නොදන්නා",
        },
    }
}

pub fn sensor_name<'a>(language: AppLanguage, english_name: &'a str) -> &'a str {
    match (language, english_name) {
        (_, "CPU") => "CPU",
        (_, "GPU") => "GPU",
        (_, "RAM") => "RAM",
        (AppLanguage::Sinhala, "Disk") => "තැටිය",
        (AppLanguage::Sinhala, "Network") => "ජාලය",
        (AppLanguage::Sinhala, "Processes") => "ක්‍රියාවලි",
        _ => english_name,
    }
}

pub fn chart_legend(language: AppLanguage, metric_label: &str) -> String {
    let metric = translate_label(language, metric_label);
    metric.to_string()
}

// Carbon intensity / setup

pub fn settings_electricity_cost(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Electricity Cost",
        AppLanguage::Sinhala => "විදුලි ගාස්තුව",
    }
}

pub fn kwh_cost_placeholder(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "e.g. 20.00",
        AppLanguage::Sinhala => "උදා. 20.00",
    }
}

pub fn kwh_cost_invalid(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Please enter a positive number (LKR/kWh)",
        AppLanguage::Sinhala => "ධන අංකයක් ඇතුළත් කරන්න (LKR/kWh)",
    }
}

pub fn setup_choose_electricity(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Enter your household billing period",
        AppLanguage::Sinhala => "ඔබගේ නිවසේ බිල් කාලසීමාව ඇතුළත් කරන්න",
    }
}

pub fn custom_kwh_cost_placeholder(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "e.g. 20.00",
        AppLanguage::Sinhala => "උදා. 20.00",
    }
}

pub fn electricity_bill(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Estimated Bill",
        AppLanguage::Sinhala => "ඇස්තමේන්තුගත බිල",
    }
}

pub fn settings_carbon_intensity(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Carbon Intensity",
        AppLanguage::Sinhala => "කාබන් තීව්‍රතාව",
    }
}

pub fn setup_welcome_title(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Welcome to WattSeal — Sri Lanka",
        AppLanguage::Sinhala => "WattSeal — ශ්‍රී ලංකාව වෙත සාදරයෙන් පිළිගනිමු",
    }
}

pub fn setup_choose_language(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Choose your language",
        AppLanguage::Sinhala => "ඔබගේ භාෂාව තෝරන්න",
    }
}

pub fn setup_choose_carbon(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Select the carbon intensity of your electricity grid",
        AppLanguage::Sinhala => "ඔබගේ විදුලි ජාලයේ කාබන් තීව්‍රතාව තෝරන්න",
    }
}

pub fn setup_confirm(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Confirm",
        AppLanguage::Sinhala => "තහවුරු කරන්න",
    }
}

pub fn custom_carbon_placeholder(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "e.g. 300",
        AppLanguage::Sinhala => "උදා. 300",
    }
}

pub fn custom_carbon_invalid(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Please enter a positive number (g CO₂/kWh)",
        AppLanguage::Sinhala => "ධන අංකයක් ඇතුළත් කරන්න (g CO₂/kWh)",
    }
}

// Sri Lankan billing

pub fn billing_title(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Sri Lankan billing",
        AppLanguage::Sinhala => "ශ්‍රී ලංකා විදුලි බිල්පත්",
    }
}

pub fn billing_description(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Enter the units from your CEB/LECO bill. Fixed monthly charges are excluded.",
        AppLanguage::Sinhala => "ඔබගේ CEB/LECO බිලේ ඒකක ඇතුළත් කරන්න. ස්ථාවර මාසික ගාස්තු මෙයට ඇතුළත් නොවේ.",
    }
}

pub fn household_units(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Household units (kWh)",
        AppLanguage::Sinhala => "නිවසේ ඒකක (kWh)",
    }
}

pub fn household_units_optional(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Household units on latest bill (optional)",
        AppLanguage::Sinhala => "අවසන් බිලේ නිවසේ ඒකක (අත්‍යවශ්‍ය නොවේ)",
    }
}

pub fn billing_start_date(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Start YYYY-MM-DD",
        AppLanguage::Sinhala => "ආරම්භය YYYY-MM-DD",
    }
}

pub fn billing_end_date(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "End YYYY-MM-DD",
        AppLanguage::Sinhala => "අවසානය YYYY-MM-DD",
    }
}

pub fn save_billing_period(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Save billing period",
        AppLanguage::Sinhala => "බිල් කාලසීමාව සුරකින්න",
    }
}

pub fn latest_periods(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Latest periods",
        AppLanguage::Sinhala => "මෑත බිල් කාලසීමා",
    }
}

pub fn edit_newest_period(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Edit newest period",
        AppLanguage::Sinhala => "අලුත්ම කාලසීමාව සංස්කරණය කරන්න",
    }
}

pub fn unknown_date(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Unknown date",
        AppLanguage::Sinhala => "නොදන්නා දිනය",
    }
}

pub fn billing_period_summary(
    language: AppLanguage,
    end_date: &str,
    household_kwh: f64,
    pc_kwh: f64,
    pc_cost_lkr: f64,
) -> String {
    match language {
        AppLanguage::English => format!(
            "{} · {:.0} household kWh · {:.2} PC kWh · Rs. {:.2}",
            end_date, household_kwh, pc_kwh, pc_cost_lkr
        ),
        AppLanguage::Sinhala => format!(
            "{} · නිවස {:.0} kWh · පරිගණකය {:.2} kWh · රු. {:.2}",
            end_date, household_kwh, pc_kwh, pc_cost_lkr
        ),
    }
}

pub fn automatic_tariff_note(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "WattSeal applies the official Sri Lankan domestic blocks automatically.",
        AppLanguage::Sinhala => "WattSeal නිල ශ්‍රී ලංකා ගෘහස්ථ ගාස්තු පරාස ස්වයංක්‍රීයව යොදයි.",
    }
}

pub fn recorded_pc_kwh(language: AppLanguage, kwh: f64) -> String {
    match language {
        AppLanguage::English => format!("{:.2} kWh recorded (estimated period)", kwh),
        AppLanguage::Sinhala => format!("{:.2} kWh සටහන් කර ඇත (ඇස්තමේන්තු කාලය)", kwh),
    }
}

pub fn enter_latest_bill(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Enter latest bill",
        AppLanguage::Sinhala => "අලුත්ම බිල ඇතුළත් කරන්න",
    }
}

pub fn billing_error_units(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Enter valid household units.",
        AppLanguage::Sinhala => "වලංගු නිවසේ ඒකක ගණනක් ඇතුළත් කරන්න.",
    }
}

pub fn billing_error_start_date(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Use YYYY-MM-DD for the start date.",
        AppLanguage::Sinhala => "ආරම්භක දිනය සඳහා YYYY-MM-DD ආකෘතිය භාවිත කරන්න.",
    }
}

pub fn billing_error_end_date(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Use YYYY-MM-DD for the end date.",
        AppLanguage::Sinhala => "අවසන් දිනය සඳහා YYYY-MM-DD ආකෘතිය භාවිත කරන්න.",
    }
}

pub fn billing_error_date_order(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "The bill end date must be after the start date.",
        AppLanguage::Sinhala => "බිලේ අවසන් දිනය ආරම්භක දිනයට පසුව විය යුතුය.",
    }
}

pub fn billing_error_save(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Could not save the billing period.",
        AppLanguage::Sinhala => "බිල් කාලසීමාව සුරැකීමට නොහැකි විය.",
    }
}

// Info modal

pub fn info_modal_current_power(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Current power",
        AppLanguage::Sinhala => "වත්මන් බලය",
    }
}

pub fn info_modal_all_time_power(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "All-time energy",
        AppLanguage::Sinhala => "මුළු ශක්තිය",
    }
}

pub fn info_modal_current_top_consumer(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Current highest consumer",
        AppLanguage::Sinhala => "වත්මන් වැඩිම පරිභෝජකයා",
    }
}

pub fn info_modal_all_time_top_consumer(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "All-time top consumer",
        AppLanguage::Sinhala => "සමස්ත වැඩිම පරිභෝජකයා",
    }
}

pub fn info_modal_top_process(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Top process",
        AppLanguage::Sinhala => "වැඩිම පරිභෝජන ක්‍රියාවලිය",
    }
}

pub fn info_modal_coming_soon(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Coming soon",
        AppLanguage::Sinhala => "ළඟදීම",
    }
}

pub fn info_modal_title(language: AppLanguage, key: &str) -> String {
    if key == CPUData::table_name_static() {
        return cpu(language).to_string();
    } else if key == GPUData::table_name_static() {
        return gpu(language).to_string();
    } else if key == RamData::table_name_static() {
        return ram(language).to_string();
    } else if key == DiskData::table_name_static() {
        return disk(language).to_string();
    } else if key == NetworkData::table_name_static() {
        return network(language).to_string();
    } else if key == TotalData::table_name_static() {
        return total(language).to_string();
    } else if key == ProcessData::table_name_static() {
        return process(language).to_string();
    } else {
        return match key {
            "system" => system(language).to_string(),
            "battery" => battery(language).to_string(),
            "display" => display(language).to_string(),
            "carbon_emissions" => match language {
                AppLanguage::English => "Carbon Emissions".to_string(),
                AppLanguage::Sinhala => "කාබන් විමෝචන".to_string(),
            },
            _ => match language {
                AppLanguage::English => "Info".to_string(),
                AppLanguage::Sinhala => "තොරතුරු".to_string(),
            },
        };
    }
}

pub fn info_modal_description(language: AppLanguage, key: &str) -> &'static str {
    if key == CPUData::table_name_static() {
        return match language {
            AppLanguage::English => {
                "The CPU (Central Processing Unit) is the brain of your computer. \
                 It executes all instructions and computations.\n\n\
                 Main power consumers:\n\
                 \u{2022} Higher clock speeds increase power draw\n\
                 \u{2022} More active cores = more consumption\n\
                 \u{2022} Intensive tasks (compilation, encoding) spike usage\n\
                 \u{2022} Higher voltages (overclocking) raise consumption"
            }
            AppLanguage::Sinhala => {
                "CPU (මධ්‍ය සැකසුම් ඒකකය) ඔබගේ පරිගණකයේ ප්‍රධාන සැකසුම් ඒකකයයි. \
                 එය සියලු උපදෙස් හා ගණනය කිරීම් ක්‍රියාත්මක කරයි.\n\n\
                 ප්‍රධාන විදුලි පරිභෝජන හේතු:\n\
                 \u{2022} වැඩි ඔරලෝසු වේගය වැඩි බලයක් භාවිත කරයි\n\
                 \u{2022} ක්‍රියාකාරී මධ්‍ය වැඩි වූ විට පරිභෝජනය වැඩිවේ\n\
                 \u{2022} සම්පාදනය හා කේතනය වැනි දැඩි කාර්ය පරිභෝජනය ඉහළ නංවයි\n\
                 \u{2022} Overclock කිරීමේ වැඩි වෝල්ටීයතාව පරිභෝජනය වැඩි කරයි"
            }
        };
    } else if key == GPUData::table_name_static() {
        return match language {
            AppLanguage::English => {
                "The GPU (Graphics Processing Unit) handles graphics rendering and \
                 parallel computations.\n\n\
                 Main power consumers:\n\
                 \u{2022} 3D rendering and gaming\n\
                 \u{2022} Video encoding / decoding\n\
                 \u{2022} AI and machine learning workloads\n\
                 \u{2022} High VRAM usage and memory bandwidth"
            }
            AppLanguage::Sinhala => {
                "GPU (ග්‍රැෆික් සැකසුම් ඒකකය) ග්‍රැෆික් දර්ශන සහ සමාන්තර ගණනය කිරීම් \
                 හසුරුවයි.\n\n\
                 ප්‍රධාන විදුලි පරිභෝජන හේතු:\n\
                 \u{2022} 3D දර්ශන හා ක්‍රීඩා\n\
                 \u{2022} වීඩියෝ කේතනය සහ විකේතනය\n\
                 \u{2022} AI හා යන්ත්‍ර ඉගෙනුම් කාර්ය\n\
                 \u{2022} ඉහළ VRAM භාවිතය හා මතක කලාප පළල"
            }
        };
    } else if key == RamData::table_name_static() {
        return match language {
            AppLanguage::English => {
                "RAM (Random Access Memory) provides fast temporary storage for running \
                 programs and active data.\n\n\
                 Main power consumers:\n\
                 \u{2022} Higher memory frequencies (MHz)\n\
                 \u{2022} More active memory modules\n\
                 \u{2022} Frequent read/write operations\n\n\
                 Overall, RAM consumes power as long as the system is on, even when idle."
            }
            AppLanguage::Sinhala => {
                "RAM මඟින් ක්‍රියාත්මක වැඩසටහන් සහ දත්ත සඳහා වේගවත් තාවකාලික ගබඩාවක් \
                 සපයයි.\n\n\
                 ප්‍රධාන විදුලි පරිභෝජන හේතු:\n\
                 \u{2022} වැඩි මතක සංඛ්‍යාත (MHz)\n\
                 \u{2022} වැඩි ක්‍රියාකාරී මතක මොඩියුල\n\
                 \u{2022} නිතර කියවීම හා ලිවීම\n\n\
                 පද්ධතිය නිෂ්ක්‍රීයව තිබුණත්, එය ක්‍රියාත්මක වන තුරු RAM විදුලිය භාවිත කරයි."
            }
        };
    } else if key == DiskData::table_name_static() {
        return match language {
            AppLanguage::English => {
                "Storage drives (SSD / HDD) provide permanent data storage for your \
                 files and system.\n\n\
                 Main power consumers:\n\
                 \u{2022} Sustained read/write operations\n\
                 \u{2022} Spinning platters (HDD)\n\
                 \u{2022} NAND write operations (SSD)\n\
                 \u{2022} Drive seeking and indexing"
            }
            AppLanguage::Sinhala => {
                "ගබඩා ධාවක (SSD / HDD) ඔබගේ ගොනු සහ පද්ධතිය ස්ථිරව ගබඩා කරයි.\n\n\
                 ප්‍රධාන විදුලි පරිභෝජන හේතු:\n\
                 \u{2022} අඛණ්ඩ කියවීම් හා ලිවීම්\n\
                 \u{2022} භ්‍රමණ තැටි (HDD)\n\
                 \u{2022} NAND ලිවීම් (SSD)\n\
                 \u{2022} තැටි සෙවීම හා සුචිගත කිරීම"
            }
        };
    } else if key == NetworkData::table_name_static() {
        // Source for network emissions:
        // D. Al Kez, A. M. Foley, D. Laverty, D. F. Del Rio, and B. Sovacool, “Exploring the sustainability challenges facing digitalization and internet data centers,” Journal of Cleaner Production, vol. 371, no. 371, p. 133633, Aug. 2022, doi: https://doi.org/10.1016/j.jclepro.2022.133633.
        return match language {
            AppLanguage::English => {
                "Network interfaces handle data transmission between your computer \
                 and other devices or the internet.\n\n\
                 Main power consumers:\n\
                 \u{2022} High data throughput\n\
                 \u{2022} Wi-Fi radio transmission\n\
                 \u{2022} Active network connections\n\
                 \u{2022} Bluetooth and wireless peripherals\n\n\
                Note: Internet usage generates indirect emissions from network infrastructure and remote servers (28\u{2013}63 g CO₂/GB), which are not included in WattSeal's measurements for your PC."
            }
            AppLanguage::Sinhala => {
                "ජාල අතුරුමුහුණත් ඔබගේ පරිගණකය, වෙනත් උපාංග සහ අන්තර්ජාලය අතර දත්ත \
                 හුවමාරුව හසුරුවයි.\n\n\
                 ප්‍රධාන විදුලි පරිභෝජන හේතු:\n\
                 \u{2022} ඉහළ දත්ත ප්‍රවාහය\n\
                 \u{2022} Wi-Fi රේඩියෝ සම්ප්‍රේෂණය\n\
                 \u{2022} සක්‍රිය ජාල සම්බන්ධතා\n\
                 \u{2022} Bluetooth හා රැහැන් රහිත උපාංග\n\n\
                 සටහන: අන්තර්ජාල යටිතල පහසුකම් හා දුරස්ථ සේවාදායක නිසා 28\u{2013}63 g CO₂/GB වක්‍ර විමෝචන ඇති විය හැකි අතර ඒවා WattSeal මිනුමට ඇතුළත් නොවේ."
            }
        };
    } else if key == ProcessData::table_name_static() {
        return match language {
            AppLanguage::English => {
                "Shows which applications consume the most power on your system.\n\n\
                 Power is estimated based on CPU and GPU (highest variable consumption) usage of each process.\n\
                 Background processes and services also contribute to total consumption."
            }
            AppLanguage::Sinhala => {
                "ඔබගේ පද්ධතියේ වැඩිම විදුලිය භාවිත කරන යෙදුම් පෙන්වයි.\n\n\
                 එක් එක් ක්‍රියාවලියේ CPU සහ GPU භාවිතය මත බලය ඇස්තමේන්තු කරයි. \
                 පසුබිම් ක්‍රියාවලි සහ සේවාද මුළු පරිභෝජනයට දායක වේ."
            }
        };
    } else if key == TotalData::table_name_static() {
        return match language {
            AppLanguage::English => {
                "Shows the total power consumption of your entire system.\n\n\
                 This is the sum of all hardware components (CPU, GPU, RAM, Disk, \
                 Network). Understanding which component consumes the most helps \
                 optimize energy usage."
            }
            AppLanguage::Sinhala => {
                "ඔබගේ මුළු පද්ධතියේ විදුලි පරිභෝජනය පෙන්වයි.\n\n\
                 මෙය CPU, GPU, RAM, තැටි සහ ජාලය ඇතුළු සියලු කොටස්වල එකතුවයි. \
                 වැඩිම පරිභෝජනය කරන කොටස හඳුනාගැනීමෙන් විදුලි භාවිතය අඩු කළ හැක."
            }
        };
    } else if key == "carbon_emissions" {
        return match language {
            // Source for manufacturing emissions:
            // N. Six, “What’s the carbon footprint of a computer?,” Le Monde.fr, Apr. 30, 2023. https://www.lemonde.fr/en/pixels/article/2023/04/30/what-s-the-carbon-footprint-of-a-computer_6024865_13.html
            // Source for water consumption:
            // M. Yañez-Barnuevo, “Data Centers and Water Consumption | Article | EESI,” Eesi.org, Jun. 25, 2025. https://www.eesi.org/articles/view/data-centers-and-water-consumption
            AppLanguage::English => {
                "These emissions reflect only the CO₂ generated by the electricity \
                 your PC consumes while running.\n\n\
                 To estimate your full carbon footprint, you should also add:\n\
                 \u{2022} Manufacturing and transport emissions (~250\u{2013}500 kg CO₂eq one-time), add more for gaming PCs, additional monitors and peripherals\n\
                 \u{2022} Network infrastructure emissions (28\u{2013}63 g CO₂/GB), which are increasing with the rise of AI\n\
                 \u{2022} Hardware disposal and e-waste emissions (varies widely, leaching of toxic materials in landfills)\n\n\
                 Note: Digital technology also consumes a lot of water for datacenter cooling (around 1,9L/kWh) and mineral extraction, especially in water-stressed regions."
            }
            AppLanguage::Sinhala => {
                "මෙම විමෝචන පෙන්වන්නේ පරිගණකය ක්‍රියාත්මක වන විට භාවිත කළ විදුලියෙන් \
                 ඇති වූ CO₂ පමණි.\n\n\
                 සම්පූර්ණ කාබන් පා සලකුණ සඳහා මෙවාද සලකා බලන්න:\n\
                 \u{2022} නිෂ්පාදන හා ප්‍රවාහන විමෝචන (~250\u{2013}500 kg CO₂eq; ගේමින් පරිගණක හා අමතර තිර සඳහා වැඩි විය හැක)\n\
                 \u{2022} ජාල යටිතල පහසුකම් විමෝචන (28\u{2013}63 g CO₂/GB)\n\
                 \u{2022} දෘඩාංග බැහැර කිරීම හා ඉලෙක්ට්‍රොනික අපද්‍රව්‍ය\n\n\
                 සටහන: දත්ත මධ්‍යස්ථාන සිසිලනයට (ආසන්නව 1.9 L/kWh) සහ ඛනිජ කැණීමටද ජලය භාවිත වේ."
            }
        };
    } else {
        return match key {
            "system" => match language {
                AppLanguage::English => {
                    "Your operating system manages all hardware resources and running \
                     software.\n\n\
                     Impact on power:\n\
                     \u{2022} Background services and scheduled tasks\n\
                     \u{2022} System indexing and updates\n\
                     \u{2022} Power plan settings affect all components\n\n\
                     You can optimize this by disabling unnecessary startup programs, background processes running in the taskbar (weather, news...), and using power-saving modes."
                }
                AppLanguage::Sinhala => {
                    "මෙහෙයුම් පද්ධතිය සියලු දෘඩාංග සම්පත් සහ ක්‍රියාත්මක මෘදුකාංග \
                     පාලනය කරයි.\n\n\
                     විදුලි භාවිතයට බලපාන දේ:\n\
                     \u{2022} පසුබිම් සේවා හා නියමිත කාර්ය\n\
                     \u{2022} පද්ධති සුචිගත කිරීම හා යාවත්කාලීන\n\
                     \u{2022} බල සැලසුම් සැකසුම් සියලු කොටස්වලට බලපායි\n\n\
                     අනවශ්‍ය ආරම්භක වැඩසටහන් සහ පසුබිම් ක්‍රියාවලි නවතා, විදුලි ඉතිරි කිරීමේ ආකාර භාවිත කිරීමෙන් පරිභෝජනය අඩු කළ හැක."
                }
            },
            "battery" => match language {
                AppLanguage::English => {
                    "The battery stores energy for portable use and affects how power is \
                     managed.\n\n\
                     Key facts:\n\
                     \u{2022} Cycle count reflects battery health and aging\n\
                     \u{2022} Design capacity decreases over time\n\
                     \u{2022} Running on battery often triggers power-saving modes\n\
                     \u{2022} Fast charging generates more heat and uses more energy"
                }
                AppLanguage::Sinhala => {
                    "බැටරිය ගෙනයන භාවිතය සඳහා ශක්තිය ගබඩා කරන අතර බල පාලනයට බලපායි.\n\n\
                     ප්‍රධාන කරුණු:\n\
                     \u{2022} චක්‍ර ගණන බැටරියේ සෞඛ්‍යය සහ වයස පෙන්වයි\n\
                     \u{2022} කාලයත් සමඟ ධාරිතාව අඩුවේ\n\
                     \u{2022} බැටරි භාවිතයේදී විදුලි ඉතිරි කිරීමේ ආකාර සක්‍රිය විය හැක\n\
                     \u{2022} වේගවත් ආරෝපණය වැඩි උෂ්ණත්වයක් හා පරිභෝජනයක් ඇති කරයි"
                }
            },
            "display" => match language {
                AppLanguage::English => {
                    "Displays are a major power consumer, especially at high brightness.\n\n\
                     Main power consumers:\n\
                     \u{2022} Screen brightness (biggest factor)\n\
                     \u{2022} Higher refresh rates (Hz)\n\
                     \u{2022} Higher resolutions\n\
                     \u{2022} HDR and wide color gamut"
                }
                AppLanguage::Sinhala => {
                    "විශේෂයෙන් ඉහළ දීප්තියේදී තිර සැලකිය යුතු විදුලියක් භාවිත කරයි.\n\n\
                     ප්‍රධාන විදුලි පරිභෝජන හේතු:\n\
                     \u{2022} තිර දීප්තිය (වැඩිම බලපෑම)\n\
                     \u{2022} වැඩි නැවුම් කිරීමේ වේගය (Hz)\n\
                     \u{2022} වැඩි විභේදනය\n\
                     \u{2022} HDR හා පුළුල් වර්ණ පරාසය"
                }
            },
            "storage" => match language {
                AppLanguage::English => {
                    "Storage drives (SSD / HDD) provide permanent data storage for your \
                     files and system.\n\n\
                     Main power consumers:\n\
                     \u{2022} Sustained read/write operations\n\
                     \u{2022} Spinning platters (HDD)\n\
                     \u{2022} NAND write operations (SSD)\n\
                     \u{2022} Drive seeking and indexing"
                }
                AppLanguage::Sinhala => {
                    "ගබඩා ධාවක (SSD / HDD) ඔබගේ ගොනු සහ පද්ධතිය ස්ථිරව ගබඩා කරයි.\n\n\
                     ප්‍රධාන විදුලි පරිභෝජන හේතු:\n\
                     \u{2022} අඛණ්ඩ කියවීම් හා ලිවීම්\n\
                     \u{2022} භ්‍රමණ තැටි (HDD)\n\
                     \u{2022} NAND ලිවීම් (SSD)\n\
                     \u{2022} තැටි සෙවීම හා සුචිගත කිරීම"
                }
            },
            _ => match language {
                AppLanguage::English => "No additional information available for this component.",
                AppLanguage::Sinhala => "මෙම කොටස සඳහා අමතර තොරතුරු නොමැත.",
            },
        };
    }
}

/// Label for measured (app-tracked) CO₂ emissions row in the carbon info modal.
pub fn carbon_info_measured(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Measured by WattSeal",
        AppLanguage::Sinhala => "WattSeal මඟින් මිනුම් කළ",
    }
}

/// Label for estimated base (manufacturing + transport) CO₂ row.
pub fn carbon_info_base(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Estimated base (manufacturing + transport)",
        AppLanguage::Sinhala => "ඇස්තමේන්තුගත මූලික අගය (නිෂ්පාදනය + ප්‍රවාහනය)",
    }
}

/// Label for estimated annual network CO₂ row.
pub fn carbon_info_annual(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Estimated annual (network usage)",
        AppLanguage::Sinhala => "ඇස්තමේන්තුගත වාර්ෂික අගය (ජාල භාවිතය)",
    }
}

/// Label for estimated all-time CO₂ total row.
pub fn carbon_info_all_time(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Estimated all-time total",
        AppLanguage::Sinhala => "ඇස්තමේන්තුගත මුළු අගය (සියලු මූලාශ්‍ර)",
    }
}

// Pick lists

#[derive(Debug, Clone, PartialEq)]
pub struct TranslatedTimeRange {
    pub range: TimeRange,
    language: AppLanguage,
}

impl TranslatedTimeRange {
    pub fn new(range: TimeRange, language: AppLanguage) -> Self {
        Self { range, language }
    }

    pub fn options_total(language: AppLanguage) -> Vec<Self> {
        TimeRange::all_total()
            .iter()
            .map(|r| Self::new(r.clone(), language))
            .collect()
    }

    pub fn options_component(language: AppLanguage) -> Vec<Self> {
        TimeRange::all_component()
            .iter()
            .map(|r| Self::new(r.clone(), language))
            .collect()
    }

    pub fn options(language: AppLanguage) -> Vec<Self> {
        Self::options_component(language)
    }
}

impl std::fmt::Display for TranslatedTimeRange {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", time_range_name(self.language, &self.range))
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct TranslatedMetricType {
    pub metric: MetricKind,
    language: AppLanguage,
}

impl TranslatedMetricType {
    pub fn new(metric: MetricKind, language: AppLanguage) -> Self {
        Self { metric, language }
    }
}

impl std::fmt::Display for TranslatedMetricType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", metric_type_name(self.language, self.metric))
    }
}

// Close dialog

pub fn close_dialog_title(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Close WattSeal",
        AppLanguage::Sinhala => "WattSeal වසන්න",
    }
}

pub fn close_dialog_description(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Do you want to close only the window, or also stop the background collector?",
        AppLanguage::Sinhala => "කවුළුව පමණක් වසන්නද, නැතිනම් පසුබිම් දත්ත එකතුකිරීමද නවත්වන්නද?",
    }
}

pub fn close_ui_only(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Close window only",
        AppLanguage::Sinhala => "කවුළුව පමණක් වසන්න",
    }
}

pub fn close_everything(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Close everything",
        AppLanguage::Sinhala => "සියල්ල වසන්න",
    }
}

pub fn star_on_github(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Star on GitHub",
        AppLanguage::Sinhala => "GitHub හි තරුවක් දෙන්න",
    }
}

pub fn report_issue(language: AppLanguage) -> &'static str {
    match language {
        AppLanguage::English => "Report Issue",
        AppLanguage::Sinhala => "ගැටලුවක් වාර්තා කරන්න",
    }
}
