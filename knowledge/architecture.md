# Architecture

## Scope

High-level map for localization, billing-period storage, and Sri Lankan
electricity-cost estimation.

## Source files

- `ui/src/app.rs`: application state, onboarding, and settings messages.
- `common/src/billing.rs`: versioned PUCSL tariff engine and incremental PC-cost
  calculation.
- `common/src/database/mod.rs`: versioned billing-period persistence and
  recorded-energy queries.
- `common/src/database/migration.rs`: schema-v3 migration and legacy-setting
  replacement.
- `ui/src/types.rs`: language and carbon-intensity models.
- `ui/src/pages/dashboard.rs`: dashboard totals and bill presentation.
- `ui/src/pages/settings.rs`: settings controls.
- `ui/src/translations.rs`: translated user-facing strings.
- `ui/src/styles/style_constants.rs`: embedded Noto Sans Sinhala fonts.

## Flow

The collector writes total-system energy samples to SQLite. For each household
billing period, the UI sums PC energy between the supplied dates and stores the
household units, recorded PC units, frozen PC cost, and tariff version.

The attributable PC energy charge is:

`charge(household kWh) - charge(household kWh - recorded PC kWh)`

Both charges use the same prorated PUCSL tariff schedule. Fixed monthly charges
are deliberately excluded. Carbon estimates independently use the selected
grams of CO2-equivalent per kWh.
