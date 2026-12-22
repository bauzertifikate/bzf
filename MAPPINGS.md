# bzf against the EPBD and the iSFP

An informative annex to the spec (CC BY 4.0). It says where each item the EPBD (Directive (EU) 2024/1275) and the
German iSFP ask for lies in a bzf project. Read on 2026-11-06:
- the directive's full text on [EUR-Lex](https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=OJ:L_202401275);
- dena's [iSFP handbook](https://www.gebaeudeforum.de/fileadmin/gebaeudeforum/Downloads/iSFP-Publikation/iSFP-Handbuch-21-12.pdf) (10/2021, corrected 09/2025) and [short guide](https://www.gebaeudeforum.de/fileadmin/gebaeudeforum/Downloads/iSFP-Publikation/iSFP-Kurzanleitung-21-12.pdf);
- dena's [news sheet](https://www.gebaeudeforum.de/fileadmin/gebaeudeforum/Downloads/iSFP-Publikation/iSFP-Infosheet-Aktuelles.pdf) (as of 16.10.2026);
- BAFA's [Merkblatt iSFP](https://www.bafa.de/SharedDocs/Downloads/DE/Energie/ebw_merkblatt_isfp_2023.pdf?__blob=publicationFile&v=4);
- the [BEG EM Richtlinie of 17.07.2026](https://www.energiewechsel.de/KAENEF/Redaktion/DE/PDF-Anlagen/BEG/beg-richtlinien-juli-2026/20260720-beg-einzelmassnahmen.pdf).

The standalone dataset proposal is [`schema/bzf-epbd/0.1/dataset.json`](schema/bzf-epbd/0.1/dataset.json), with
examples in [`examples/bzf-epbd/`](examples/bzf-epbd/). This annex records the mapping rationale; it does not claim
that BZF is an official EU exchange format or that schema validation proves regulatory compliance.

What "where" means:

| Kind | Meaning |
|---|---|
| **stored** | A field of a bzf document: the fact as it is, entered or received |
| **derived** | Worked out from stored facts by the method that issues the document (DIN V 18599 for the iSFP, DIN/TS 18599 for the GModG certificate, BAFA's rating rules for the iSFP's colours). Never stored in the model. It reaches a reader as figures of an issue |
| **issued** | In the issued document (`Versendet/…`), whose files keep their owner's format (DIBt's, BAFA's), with `versand.json` naming the type, format, registration, inputs and headline figures |
| **outside** | Content of the issued document that is no fact about the building: legal text, advice, contacts |

## The directive asks for results, and for the inputs behind them

The directive names no data format (no XML, JSON, IFC or BIM) and no building identifier. It asks for
"machine-readable" certificates (Art. 19(4)), a passport "in a digital format suitable for printing" (Art. 12(4)), and
databases behind "an appropriate digital interface" (Art. 22(2)). The formats are left to implementing acts on
data-access interoperability (Art. 16(5)) and on the templates for the Building Stock Observatory (Art. 22(6)).

What makes the model matter is **Art. 20(8)**: every certificate is uploaded to the database "including all necessary
data required for the calculation". Together with Annex I (the calculation's inputs) and Annex VI (inputs checked
against product certificates and plans), the inputs travel with the result. In bzf they are the building document
with its systems, kept with the issue by hash (`versand.json` `inputs`).

## EPBD Annex V: the energy performance certificate

| Item (Annex V) | In bzf | Kind |
|---|---|---|
| Energy performance class; primary and final energy per m² and year; on-site renewable share; operational GHG; life-cycle GWP if available | `versand.json` `figures` (`class`, `primaryEnergy`, `finalEnergy`, `renewableShare`, `emissions`, `lifeCycleGwp`) | derived, issued |
| Primary and final consumption in kWh/MWh; renewable production, main carrier and renewable source; energy needs | `figures` (`energyNeed`, `renewableProduction`; the absolute energy is the per-m² figure on `area`); carrier and source from the producing `systems[]` | derived, issued |
| Can react to external signals (yes/no) | `systems[].signals`; as the issuer assessed it, `versand.json` `assessments.reactsToSignals` | stored, issued |
| Heat distribution can run at low temperature (yes/no) | `systems[].flowTemperature` of the distribution and emitters; as assessed, `assessments.lowTemperatureHeating` | stored, then derived; issued |
| One-stop shop contact | `versand.json` `oneStopShop` | issued |
| Optional: energy use, peak load, generator size, carrier and main element type per use (heating, cooling, hot water, ventilation, lighting) | `figures[].uses` (energy need, final and primary energy, peak load per use); `systems[]` (`kind`, `type`, `services`, `carrier`, `output`) | issued, stored |
| Optional: average U-value of opaque and of transparent elements; most common window type | constructions' layers and `openings[].uValue`, `glazing`, `frame` | derived from stored |
| Optional: overheating risk; PM2.5; GHG emission class; carbon removals by temporary storage | `assessments.overheatingRisk`; `figures` (`pm25`, `emissionClass`, `carbonRemovals`) | issued |
| Optional: feasibility of more efficient temperatures for heating, hot water, air-conditioning (Art. 19(8)) | `assessments` (`lowTemperatureHeating`, `lowTemperatureHotWater`, `lowTemperatureCooling`) | issued |
| Optional: the district heating network's local primary energy and emission factors | `systems[].factors` of the `districtHeatingStation` | stored |
| Optional: fixed indoor-quality sensors and controls | `systems[]` of kind `automation`, type `indoorQualitySensors` or `indoorQualityControls` | stored |
| Optional: EV charging points, number and type | `systems[]` of kind `chargingPoint` with `count`, `type`, `output` | stored |
| Optional: energy storage, type and size | `systems[]` of kind `battery` (`energy`) or `thermalStorage` (`volume`) | stored |
| Optional: remaining lifespan of heating and AC | `systems[].year`, `endOfLife` | stored |
| Optional: metered consumption | `consumption/<id>.json` | stored |
| Optional: district heating connection or potential | `systems[]` of kind `districtHeatingStation`; `roadmaps[].heatNetwork`; as a certificate states it, `assessments.heatNetwork` | stored, issued |
| Optional: renovation passport available; SRI assessed and its value; logbook available | an issue of type `renovationRoadmap`; an issue of type `sri` with `figures[].smartReadiness`; the logbook is where the project is kept | issued, outside |
| Not in the template, but in § 85 GEG and DIBt's registration | `address`, `year`, `use`, `category`, `identifiers` on the building; registration number in `versand.json` `registrations` | stored |
| The calculation's outputs (Annex I 2, 3): energy per use; total, non-renewable and renewable primary energy; life-cycle GWP per stage (Annex III) | `figures` (`uses`, `primaryEnergy`, `primaryEnergyTotal`, `primaryEnergyRenewable`, `lifeCycleGwpStages`) | issued |
| The calculation's inputs (Annex I 4, 5; Art. 20(8)): thermal capacity, insulation, thermal bridges, passive solar and shading, air-tightness, systems with their efficiencies | layers with `lambda`, `density`, `heatCapacity`, inhomogeneous layers by their `parts`, air layers with their ventilation (`air`); `thermalBridges`; `openings[].gValue`, `lightTransmittance`, `shading`; `airtightness`; `systems[]` with `efficiency`, `scop`, `seer`, `heatRecovery`, `airflow`, `specificFanPower`, `power`, `insulation`, `standingLoss`, `automationClass`; spaces' `designTemperature` and `internalGains` where they differ from the method's standard conditions | stored |
| Reference values: minimum requirements, MEPS, nearly zero-energy and zero-emission (Art. 19(1)) | `figures[].references`, as they apply to the building | issued |
| The certificate's recommendations (Art. 19(5) to (7)) | a roadmap of scheme `epc-recommendations`, each recommendation a step with its figures | stored, issued |

## EPBD Annex VIII and Art. 12: the renovation passport (in Germany, the iSFP)

| Item (Annex VIII) | In bzf | Kind |
|---|---|---|
| Current energy performance | `figures` with `state: "current"` | derived, issued |
| Graphic roadmap of the staged deep renovation | `roadmaps/<id>.json` `steps` | stored |
| National requirements (minimum requirements, MEPS, fossil phase-out, with dates) | the issued document | outside |
| Why the steps come in this order | `steps[].rationale` | stored |
| Per step: measures with technology and material options | `steps[].measures` with `options`, `changes` (a value only an energy program's own model holds, such as a hydraulic balance, as a change of the op `app`) | stored |
| Per step: primary and final energy savings (kWh and %), GHG reduction, bill savings with the price assumptions, class after the step | `figures` per step (`state`: the step's id); prices in `assumptions` | derived (prices stored), issued |
| District-heating potential | `heatNetwork` | stored |
| Renewable generation and self-consumption after renovation | `figures` with `state: "target"` (`renewableShare`, `selfConsumption`) | derived, issued |
| Circularity and whole-life GHG options; health, comfort, adaptation benefits | `measures[].options`, `product.epd` on materials and systems; benefits in the issued document | stored, outside |
| Funding sources with links | `measures[].funding` (`programme`, `url`) | stored |
| Advisory services, one-stop shops | `versand.json` `oneStopShop`; other advice in the issued document | issued, outside |
| May: timing of steps; time a step takes | `steps[].year`, `until`, `trigger`; `duration` | stored |
| May: costs per step, payback with and without subsidy | `costs/<id>.json` (commercial), each figure with its `source`; payback derived | stored, derived |
| May: technologies with their advantages and disadvantages | `measures[].description`, `options`, `advantages`, `disadvantages` | stored |
| May: lifetime and maintenance costs | `measures[].lifetime`; `costs/<id>.json` `maintenanceYearly` (commercial); `systems[].endOfLife` | stored |
| May: seismic safety, where relevant | the building's `seismic` (`zone`, `note`) | stored |
| May: past major renovations and envelope replacements | steps with `status: "done"`; `year` on every built item | stored |
| May: trades and local contractors | `measures[].trades` | stored |
| Issued after an on-site visit (Art. 12(3)) | `visit` | stored |
| Uploaded to the database and reachable from the logbook (Art. 12(7), (8)) | an issue of type `renovationRoadmap` with `registrations` | issued |

## The iSFP

The iSFP has two documents, "Mein Sanierungsfahrplan" and "Umsetzungshilfe für meine Maßnahmen", printed by BAFA's
Druckapplikation (version 2.7.x from 01.12.2026). The balancing software hands it project and balance data through an
interface BAFA gives only to software makers under a usage agreement. Its format is not published, so an issued iSFP's
data file is named only by `"format": "bafa-isfp"`.

| iSFP | In bzf | Kind |
|---|---|---|
| Address, Energieberater, BAFA-Beraternummer, Vorgangsnummer | building `address`; the Energieberater as a party (`identifiers`); the Vorgangsnummer as a `registrations` entry | stored (party data stays with its organisation) |
| "Ihr Haus heute": building data, past renovations, photos | the building; done steps; received files of `type: "photo"` | stored |
| Colour classes of the whole building (7, on primary energy) and of 8 components: walls, roof or top ceiling, windows and doors, floor (7 each on area-weighted U with BAFA's correction factors), heating and hot water (9, on e_g,p), distribution (7), ventilation (8) | the rated items and their constructions and systems; `measures[].components` groups them | derived (BAFA's rules), issued |
| 2 to 5 packages of up to 5 components, or all at once | `steps` with `measures` | stored |
| Timing: a year, a range, or a trigger | `year`, `until`, `trigger` | stored |
| Target values per measure: U-value, thickness, WLS; efficiency, JAZ (as `seasonalPerformanceFactor`, before 0.6 as `scop`), solar fraction, collector area, storage, heat recovery, PV kWp, battery kWh | `measures[].targets`; the new constructions and systems in `changes` | stored |
| Execution variants (up to 3 per component), short description, "Zu beachten" | `options`, `description`, `requirements` | stored |
| Per package: investment, Sowieso-Kosten, BEG funding in € | `costs/<id>.json` per measure (`investment`, `anywayCosts`, `funding`), each with where it comes from (`source`: an offer, the funding guideline); the package's sums derived | stored (commercial) |
| Primary energy, final energy, CO₂ and energy costs after each step, savings in % | `figures` per step | derived, issued |
| Energy costs calibrated to 36 months of consumption | `consumption/<id>.json`: periods with their calorific basis and value, wood type and hot-water share as billed, and by the meters' `services` whether the amounts hold hot water; prices and their source in `assumptions` | stored, then derived |
| Effizienzhaus level reached | `figures[].standard`; `target.standard` | derived, issued |
| Heat networks and municipal heat planning (since 2.6) | `heatNetwork` | stored |
| Energieausweis class and renewable figure (since 2.6) | the certificate's issue `figures` | issued |
| Technical documentation: U-value tables, envelope and systems per state, elevations | constructions, openings, systems; the state after each step from `changes` (after a change of the op `app`, only by the program whose change it is); drawings derived from the geometry | derived from stored |
| User-influence table (temperatures, presence, room use) | the balancing software's own document (reserved app folder) | not in the model |
| Datenblatt zur Qualitätssicherung (heated volume, thermal-bridge allowance, primary energy) | the method; the allowance is the balancing software's setting | derived |
| BEG check that a measure is the iSFP's (Richtlinie 9.2.4), iSFP bonus within 15 years | the issued iSFP with its `time`; `measures[].targets` to compare against | stored, issued |

## DIN/TS 18599 and the life-cycle assessment: what they take from one building

Both calculations read the same building document; each keeps its own choices in its own documents (drafts since
0.4).

| What the method needs | In bzf | Kind |
|---|---|---|
| A space's use profile of DIN/TS 18599-10, from which the balance forms its zones | `spaces[].classifications`, scheme `de:din18599-10:<edition>` (`2025-10`): the editions number the profiles differently | stored (the zones derived) |
| A space's DIN 277 group (NUF, TF, VF) | `spaces[].classifications`, scheme `de:din277:<edition>` (`2021-08`). Before 0.6 it lay in `spaces[].use`, which a reader still takes where no such classification is there | stored |
| A shaft, whose clear cross-section DIN 277:2021-08 §§6.1 to 6.3 counts on each storey it passes (over 1 m² in the net room area, else in the construction area), and an opening through a slab that is the shaft rather than an air space | `spaces[].shaft` (`installation`, `lift`), a space on each storey; its group (installation shaft TF, lift shaft VF as a rule) as its DIN 277 classification. From IFC, an `IfcSpace` the source marks as a shaft (IFC's `IfcSpaceTypeEnum` has no shaft: by its `ObjectType` or a property set the source documents) | stored (the areas derived) |
| The Bauwerkszuordnung that sets a building's or a space's class for a life-cycle assessment | `classifications`, scheme `de:bwz` | stored |
| A room programme before the rooms are drawn: net floor area per use | stated spaces: `area` and `classifications`, optionally `within` a drawn or bounded space | stored |
| A zone of DIN/TS 18599-1:2025-10 (6) and its standard conditions (DIN/TS 18599-10:2025-10: set points, hours of use, outside air, illuminance, internal gains, hot water per m²) | not in the model: the zones are derived from the spaces' profiles and the systems that serve them; the conditions are the method's by profile and edition | derived |
| A space's occupancy, for the internal gains DIN/TS 18599-10:2025-10 Anhang A gives its profile at that occupancy | `spaces[].occupancy` (`low`, `medium`, `high`), read in the edition of the space's profile | stored (the gains derived) |
| The row of DIN/TS 18599-10:2025-10 Tabelle 10 (hot water by use), where a profile has several | `spaces[].hotWaterUse`, the format's own names, by profile: 8 `staffHandWashing` (hand washing for staff only), `allHandWashing` (for all users); 10 `barracks`, `residentialHome`, `careWard` (hospital, care), `kitchenPreparation`, `kitchenDishwasher`; 40 `careWard`, `kitchenPreparation`, `kitchenDishwasher`; 11 `hotelUpper`, `hotelMiddle`, `hotelLower`; 13 `kitchenPreparation`, `kitchenDishwasher` (restaurant); 14 `kitchenPreparation`, `kitchenDishwasher` (up to 500 meals), `largeKitchenPreparation`, `largeKitchenDishwasher` (more than 500); 22, 23, 24 `showers`, `noShowers`. A profile with one row needs none | stored (the demand derived) |
| Which systems serve which spaces, so that spaces of one profile split into zones by heating, air handling and cooling (DIN/TS 18599-1:2025-10, 6) | `systems[].serves` (all of the building where absent) and `feeds` | stored |
| The lamps and their gear, for the table method (DIN/TS 18599-4:2025-10 5.4.2, Tabelle 6) where the system power is not stated | `systems[]` of kind `lighting`: `type` (`led`, `ledBand`, `ledTube`, `fluorescentElectronic`, …) and `year` (LED values to 2018 or later) | stored |
| The installed system power P_j,Ist of the luminaires with their gear (DIN/TS 18599-4:2025-10 5.4.5, eq. 17) | `power` of a lighting system, kW | stored |
| The luminaires' light distribution, for the table method (DIN/TS 18599-4:2025-10 Tabelle 5) where the system power is not stated | `lightDistribution` on a lighting system | stored |
| The lighting's control by daylight, presence detection, constant light, the daylit area switched apart (DIN/TS 18599-4:2025-10 Tabellen 26 and 29, 5.4.6, 5.2.2) | `lightingControl` on a lighting system | stored |
| Sun and glare protection for the daylight of facade windows (DIN/TS 18599-4:2025-10 Tabelle 16; roof lights 5.5.3) | `shading`, `shadingControl` (`daylightTracking` is the automatic class, `manual` and `motorised` glare protection) and `lightRedirecting` on openings, roof openings and dormer openings | stored (the class derived) |
| Solar-control glazing, which the reference building takes into account (GModG 2027 Anlage 2 Nr. 1.14) | `solarControl` on openings, roof openings and dormer openings | stored |
| The glazing's own U_g (EN 673), from which a method may work out a window's U_w (EN ISO 10077-1) or a curtain wall's field's U_cw (EN ISO 12631) with the frame's U_f and the glass edge's ψ | `glazingUValue` on openings, roof openings and dormer openings, never read as their `uValue`; U_f, the frame's share and ψ are not in the format | stored (U_w, U_cw derived) |
| A construction's thermal transmittance U: from its layers (DIN EN ISO 6946) where they are complete (every layer with its conductivity, its `parts` or `air`); else as a document states it (a data sheet, an earlier proof) | the construction's `layers`; else `uValue` on the construction, its proof in the construction's `evidence` (`/uValue`) | derived from stored; else stored |
| A construction's row of Tabelle 2 of the Bek. 2020 (Regeln zur Datenaufnahme und Datenverwendung im Wohngebäudebestand, BAnz AT 04.12.2020 B1), as recorded on site | `classifications` of the construction, scheme `de:bek2020`, the row by its name (`wand_hochlochziegel`); the table's U-value by the building's year is the method's | stored (the U-value derived) |
| An air handling unit's heating and cooling coils (DIN/TS 18599-3:2025-10 Tabelle 7; DIN/TS 18599-7:2025-10 5.4.5) | `heatingCoil`, `coolingCoil` on a ventilation unit, what heats or cools them by `feeds`; `airflow`, `heatRecovery`, `specificFanPower` as before | stored |
| Its humidifier and humidity requirement (DIN/TS 18599-3:2025-10 7.2, Tabelle 7; DIN/TS 18599-7:2025-10 Tabellen 20 and 41, the steam generator) | `humidification`, `humidityRequirement` on a ventilation unit; a steam humidifier's generator the system of type `steam` feeding it, by its carrier | stored |
| The unit's demand control (DIN/TS 18599-7:2025-10 Tabelle 12, the classes of DIN EN 16798-3:2017-11) and a variable air volume (DIN/TS 18599-3:2025-10 5.5) | `airflowControl`, `variableAirflow` on a ventilation unit | stored |
| The cooling system of a non-residential zone (DIN/TS 18599-7:2025-10 Tabelle 29; DIN/TS 18599-6:2025-10 for dwellings) | `type` of a cooling unit (`windowUnit`, `split`, `multiSplit`, `vrf`, `rooftop`, `chiller`, `sorption`, `passive`), its size by `output`, `seer`, `refrigerant`; a heat pump that also cools is a `heatPump` with `cooling` among its `services`, its cooling by `coolingOutput` and `seer` (an air-source one is taken as an air-cooled chiller) | stored |
| A chiller's compressor, its part-load control and its heat rejection (DIN/TS 18599-7:2025-10 Tabellen 23 to 26; Tabelle 38 for room units) | `compressor`, `compressorControl`, `condenser` on a cooling unit or a heat pump serving `cooling` | stored (the table's class derived) |
| The chilled water's temperature level (DIN/TS 18599-7:2025-10, cold or warm water) | `chilledWaterTemperature`, °C, on the cooling unit, a heat pump serving `cooling`, or the distribution or emitters serving `cooling`; `flowTemperature` stays the heating's | stored (the level derived) |
| How chilled water reaches the rooms (DIN/TS 18599-7:2025-10 Tabelle 14) | the emitters a cooling unit feeds: `type` `fanCoil`, `wallOrCeiling`, `underfloor`, `radiators` | stored |
| Decentral water heaters (DIN/TS 18599-8:2025-10) | an `electricHeater` serving `hotWater`, `type` `instantaneousHydraulic`, `instantaneousElectronic` or `storage`, with `count` | stored |
| A heating distribution's hydraulic balancing and the control of its circulating pump (DIN/TS 18599-5) | `balancing`, `pumpControl` on a distribution | stored |
| A hot-water distribution's circulation loop (DIN/TS 18599-8) | `circulation` on a distribution whose `services` include `hotWater` | stored |
| The room temperature control and where the radiators stand (DIN/TS 18599-5) | `roomTemperatureControl` (`kind`, `certified`) and `radiatorPlacement` on emitters | stored |
| How the generators of one plant share the load, and their switching order (DIN/TS 18599-5, 6.5.4.2) | `sharing` (the same on each generator of the plant) and `switchingOrder` on each heat generator that feeds the same systems | stored |
| A decentral hall heater, generation and emission in one unit in a room over 4 m (DIN/TS 18599-5 6.5.5.6, Tabellen 19, 22 and 59, eq. 261/262) | a system of kind `hallHeater` heating the hall it `serves`, feeding nothing: `type` `warmAir`, `darkRadiator`, `luminousRadiator` or `luminousIndirect`, `carrier`, `condensing`, `modulating`, one unit's `output` and their `count`; a warm-air heater's `fan`, `airCirculation`, `outlet` and `lowOutlet`; a radiator's `grade` (`standard`, `improved`) or its maker's `radiationFactor` | stored |
| A hall's own emitters on a heating water network: water-fed air heaters and ceiling radiant panels (DIN/TS 18599-5 6.2.2.4.8, Tabellen 19 and 23) | emitters of `type` `airHeater` (with `airCirculation`, `outlet`, `lowOutlet`, `motor`) or `ceilingRadiantPanel` (with `grade` `simple`, `standard` or `improved` and `wallDistance`), fed by the plant's distribution, serving the hall's spaces | stored |
| Whether a zone is a hall (a room over 4 m, DIN/TS 18599-5; GModG 2027 Anlage 2 Nr. 4.4) | the zone's net air volume over its area, the clear heights from the storeys' levels and the slabs and roof plates over the rooms | derived |
| The building automation class (DIN/TS 18599-11:2025-10, EN ISO 52120-1) | `automationClass` of a system of kind `automation` | stored |
| A cost group of DIN 276 as the source or planner states it | `classifications`, scheme `de:din276` with its edition (`de:din276:2018-12`) | stored; one the method works out is derived |
| A product's EPD or other declaration, by its dataset | `product.declarations` (`datasetRef`) | stored |
| The dataset the calculation takes for a layer or item | the calculation's own document, holding on to the layer by `layer.id` | not in the model |
| How a quantity or value is proven (EN 15978's grades: design figure, measured, delivered) | `evidence` on the item, per field | stored |
| Every material of the structure and finishes (QNG: KG 300, all layers; the cut-off needs a quantity for each) | the layers of walls, slabs and roof plates, and `components` (columns, beams, footings, piles, stairs, ramps, railings, members, plates, coverings) with their `body` or kept `solid` | stored (quantities derived) |
| A curtain wall's glazing, spandrels and frame | a wall with `facade: "curtainWall"`: openings, its construction, components of kind `member` | stored |
| Reinforcement of concrete, a ratio the structural engineer states | `material.constituents` (`massPerVolume`), its evidence on the item; a ratio nobody stated is the calculation's assumption | stored, or not in the model |
| Reinforcement the source models as elements (bars, meshes, tendons) | `components` of kind `reinforcement`, `of` the item they lie in; they are its reinforcement: every constituent of the role `reinforcement` of its materials is shown beside them, never counted, and none is assumed | stored |
| Several materials of one item without one of them being the material (a material list, a constituent set, a profile set of several) | a material with `constituentsOnly`, each named material a constituent with the share its source states: `massPerVolume`, `massFraction`, `fraction` where the source does not say whether by mass or by volume, or none | stored (an unstated share is the calculation's assumption) |
| Quantities as installed, from delivery notes (DIN SPEC 91606 Annex A) | `installed` on the building, with evidence `delivered`; the order of an amount's sources in `building.json` | stored |
| A quantity the source model states for an element (IFC base quantities) | `components[].quantities` | stored |
| The exact volume of an element the model gave (a curved or gabled wall) | the item's `solid`, kept in the plan import | stored in the import |
| Operational energy for B6: the balance's final energy per month by carrier, service and generator, before the building's own electricity and the credit for it; each PV system's yield per month, its battery and the parts of the electricity its self-use moves into the day; the reference building's primary energy (QNG's benchmark), or why it was refused | the energy balance's result record, `result.json` `delivered`, `generation` and `reference` of the state, the record named by its hash | derived (a result's, never the model's) |
| Operational energy of QNG's benchmark for a non-residential building (QNG Anhang 3.2.1.2 §2.2.1, Tabelle 12): the modified reference building's final energy per month by carrier, service and generator, before the benchmark's reduction factor (Tabelle 11), what was done to each zone (cooling, ventilation) | the energy balance's result record, `result.json` `qngNwReference` of the state (`delivered`, `zones`, `assumptions`), the record named by its hash | derived (a result's, never the model's) |
| Lifts for B6 (usage category and efficiency class of VDI 4707-1, rated load, speed), escalators, tanks | `systems` of kind `lift`, `escalator`, `tank` with their fields | stored |
| F-gases: substance and charge per plant (B1) | `refrigerant` on any system | stored |
| PV outside the plot: ownership and a direct connection (DIN SPEC 91606 Annex A) | `offSiteGeneration` on the building, with `ownership` and `connection`; never a system, so no energy balance credits it | stored |
| A material's name in the source model, for the way back | `material.source.texts`, kept when the material is renamed | stored |
| A component's type in the source model (a column family's type), for the way back | `components[].sourceType`: the type's ids and name; a construction holds its type's in its own `source` | stored |

From an IFC model, a reader takes `IfcColumn`, `IfcBeam`, `IfcFooting`, `IfcPile`, `IfcStair` (or its flights),
`IfcRamp`, `IfcRailing`, `IfcMember`, `IfcPlate` and `IfcCovering` as components of those kinds (a covering of type
`FLOORING` as the storey's `floor` where it is the first, else as a component; a covering that insulates, as an
`INSULATION` lining, as a layer of its item's construction, since a covering never enters a U-value); an `IfcCurtainWall` as a wall with
`facade`, its panels as openings to the members' axes (to the wall's edge where nothing lies beyond) and its members, a
glass panel's `Pset_PlateCommon.ThermalTransmittance` as its field's `glazingUValue`, never its `uValue`; a window's or
door's `Pset_DoorWindowGlazingType.ThermalTransmittanceWinter` (the glazing's own, IFC2X3 and IFC4) as its `glazingUValue`; an `IfcExtrudedAreaSolid` as an extrusion
`body` (an `IfcArbitraryProfileDefWithVoids` with its holes) where its section can be given in whole millimetres within
1 % of its area and its `ExtrudedDirection` is at right angles to the profile, and otherwise (a thin section, a curved
profile such as `IfcCircleProfileDef`, an oblique extrusion), like any other representation, as a kept solid; an
`IfcMaterialConstituentSet`, an `IfcMaterialList` of several materials and an `IfcMaterialProfileSet` of several materials as
a material that is only its constituents (`constituentsOnly`), each with the share the model states (a constituent's
`Fraction`, "volume or weight" by IFC's definition, as `fraction`; a list gives none); `Pset_ConcreteElementGeneral`'s
`ReinforcementVolumeRatio` (an `IfcMassDensityMeasure`, kg/m³) as a constituent of the element's concrete by
`massPerVolume` with the `role` `reinforcement`; `IfcReinforcingBar`, `IfcReinforcingMesh`, `IfcTendon` and `IfcTendonAnchor` as components of kind
`reinforcement`, `of` the element that aggregates them; the `Qto_…BaseQuantities` as `quantities`; the type an element is typed by (`IfcRelDefinesByType`, an
`IfcColumnType`) as its `sourceType`, with the type's GlobalId and name; an
`IfcTransportElement` of type `ELEVATOR` or `ESCALATOR` as a lift or an escalator, and an `IfcTank` as a tank.

## The way back into a source model and IFC

A table of values per item ([`item-values.json`](schema/bzf/1/item-values.json), README, "Values back into the source
model") names in its `mapping` where each value goes. For the IFC output, these IFC 4.3 properties take the format's
value names, as the property set definitions of the IFC 4.3 development repository list them (read on 2026-12-01). The
two environmental property sets are marked as under development and are little used; they hold no split by
life-cycle module, so a value per module goes to them only as a total or stays in the table.

| Value | Row | IFC 4.3 property |
|---|---|---|
| `bzf:uValue` | type | `ThermalTransmittance` of the element's common property set (`Pset_WallCommon`, `Pset_SlabCommon`, `Pset_RoofCommon`, `Pset_WindowCommon`, `Pset_DoorCommon`) |
| `bzf:gwp…` as an element's total | element | `Pset_EnvironmentalImpactValues.ClimateChange` |
| `bzf:gwp…` per declared unit | type, material | `Pset_EnvironmentalImpactIndicators.ClimateChangePerUnit`, with its `FunctionalUnitReference` and `Unit` |
| `bzf:serviceLife` | type, material | `Pset_EnvironmentalImpactIndicators.ExpectedServiceLife` |

The other values (`bzf:dataset`, `bzf:zone`, `bzf:costGroup`, `bzf:dataQuality`) have no IFC property of their own;
a project names the property set its exchange requirements give them. In an authoring application, a value of an
element row goes to an instance parameter, one of a type row to a type parameter, and one of a material row to the
material; a value per layer of a build-up has no instance of its own and goes to the type or the material.

## What the format leaves to others

- **The methods.** How DIN V 18599 or DIN/TS 18599 balance a building, and BAFA's rating rules and correction
  factors, are not in the format. What a method assumes for an item (a default by kind and year) is never stored in the model; a result record names
  what its method assumed (`result.json` `assumptions`), since 0.4 by its `kind` (stated, the method's default, the
  less favourable end of a rule, a reading) and, with `item` and `field`, where in the building document the value
  would go. What the program's calculation rests on and where it departs from the methods' editions are its own ids
  (`result.json` `tags`, `deviations`), whether its result may be issued as it stands the record's `status`.
- **The issued formats.** The certificate data for 2027 (its XML schema is public since December 2026, with the federal
  [reference generator](https://gitlab.opencode.de/bafa/bfee/energieausweis-referenzimplementierung)), BAFA's iSFP data (not public) and GAEB
  belong to their owners. bzf keeps their files and names them.
- **Advice and law.** National requirements, one-stop-shop contacts, benefit texts and the one-stop shop's own
  record are the issued documents' content.
- **A building identifier.** The directive defines none and Germany has none. `identifiers` holds the cadastre's
  (ALKIS) id as `de:alkis` and leaves room for a national one (`<country>:building-id`).
