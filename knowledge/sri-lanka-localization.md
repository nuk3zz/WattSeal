# Sri Lankan Localization

## Scope

Decisions and verified inputs for the Sri Lankan version of WattSeal.

## Intended behavior

- Display electricity costs in Sri Lankan rupees (`LKR` / `Rs.`), not US
  dollars.
- Offer Sri Lanka as the first/default grid carbon-intensity option.
- Apply the domestic block tariff automatically from household bill units and
  dates instead of asking the user to choose one marginal rate.
- Support English and Sinhala only and bundle Noto Sans Sinhala fonts.
- Keep the original project name, license, and upstream attribution visible.

## Verified sources and values

### Grid emissions

The Sri Lanka Sustainable Energy Authority's *Sri Lanka Energy Balance 2022*,
table 9.1, reports an average emission factor of `0.4173 kg CO2/kWh`, equivalent
to `417.3 g CO2/kWh`. The report states that the average emission factor is the
appropriate figure for reporting an electricity user's carbon footprint.

Source:
<https://www.energy.gov.lk/images/energy-balance/energy-balance-2022.pdf>

### Domestic electricity tariff

The Public Utilities Commission of Sri Lanka's May 2026 tariff decision,
Annex 2, establishes the approved domestic tariff effective 11 May 2026. The
block limits are prorated by `billing days / 30`.

| Household total | Energy-charge structure |
|---|---|
| Up to 60 units | First 30 at Rs. 5; next 30 at Rs. 9 |
| 61-180 units | First 60 at Rs. 14; next 30 at Rs. 20; next 30 at Rs. 28; next 60 at Rs. 44 |
| Above 180 units | First 180 at Rs. 32.50; remainder at Rs. 100 |

Source:
<https://www.pucsl.gov.lk/wp-content/uploads/2026/05/Full-Final_Decision-on-Electricity-Tariffs-May-2026.pdf>

## Limitations

- WattSeal calculates only the incremental energy charge attributable to the
  monitored computer, not the complete household bill.
- Fixed monthly charges are excluded.
- PC energy is counted only while WattSeal's collector is running.
- Before a new bill is entered, the previous household total is used to
  estimate the current period and the UI labels it as estimated.
- Tariffs and grid-emission factors can change, so their effective/publication
  dates must remain visible. Tariffs are bundled and versioned in releases;
  the app does not scrape tariff PDFs at runtime.
