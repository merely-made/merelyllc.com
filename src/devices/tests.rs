use super::*;

fn valid_manifest() -> String {
    r#"
schema = "mer3ly.device-catalog/v2"

[[device]]
id = "bench-radio"
order = 1
name = "Bench radio"
role = "A radio for bench work"
summary = "A checked development specimen."
status = "development-specimen"
form = "desktop"
board = "Example board"
processor = "Example processor"
radio = "Example radio"
interaction = "One button"
power = "USB bench power"
antenna = "Open"
enclosure = "Open"
recipe_state = "Incomplete"
source_repository = "https://github.com/merely-made/retinue"
source_document = "firmware/example/README.md"

[device.authorization]
state = "open"
device = "Grant review open"
antenna = "Antenna review open"
operating_envelope = "Operating envelope review open"
note = "Authorization review is open."

[[device.network_support]]
name = "Reticulum"
state = "demonstrated"
note = "Bench proof only."

[[device.flash_recipe]]
package_id = "retinue.test"
name = "Retinue"

[[device.evidence]]
label = "Radio carriage"
state = "partial"
note = "One hop only."

[[device.open_requirement]]
label = "Enclosure"
note = "Needs a checked print."
"#
    .to_owned()
}

#[test]
fn valid_manifest_parses() {
    let catalog = DeviceCatalog::parse(&valid_manifest()).expect("valid device catalog");
    assert_eq!(catalog.device.len(), 1);
}

#[test]
fn catalog_rejects_a_sale_record() {
    let text = valid_manifest().replace(
        "[[device.network_support]]",
        "[device.sale]\nstate = \"available\"\nnote = \"For sale.\"\n\n[[device.network_support]]",
    );
    DeviceCatalog::parse(&text).expect_err("the catalog sells nothing");
}

#[test]
fn every_entry_discloses_what_is_missing() {
    let text = valid_manifest().replace(
        "[[device.open_requirement]]\nlabel = \"Enclosure\"\nnote = \"Needs a checked print.\"",
        "",
    );
    let error = DeviceCatalog::parse(&text).expect_err("open requirements are required");
    assert!(
        error
            .to_string()
            .contains("must disclose open requirements")
    );
}

#[test]
fn local_receipt_path_is_rejected() {
    let text =
        valid_manifest().replace("firmware/example/README.md", "C:/Users/person/private.txt");
    let error = DeviceCatalog::parse(&text).expect_err("local path must fail");
    assert!(error.to_string().contains("private marker"));
}
