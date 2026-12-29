# Commander mode: received-files folder per Ferry device, HEIC to JPG

Fork feature (Commander mode only). Approved by the owner on 2026-12-29.

## Why

The owner pairs a laptop and an iPhone with this PC through Ferry. Files from each device should land in that device's own
folder, and the iPhone's HEIC photos should arrive as JPG files every Windows program opens.

## What the owner sees

Settings → Add-ons → Ferry, section "Trusted devices", with Commander mode on. Each trusted device's card gets, under its name:

```
iPhone                                                        [Forget]
  Received files: F:\Photos\iPhone              [Default] [Change...]
  Convert HEIC to JPG                                          [ On ]
  The HEIC originals            [Keep in a "HEIC" folder | Delete]
```

- **Received files**: the folder this device's files go into. Empty means the shared "Received files" folder. Default clears
  it, Change... picks a folder (the same picker as the shared row).
- **Convert HEIC to JPG**: off by default.
- **The HEIC originals** (shown only with the switch on): keep (the default) or delete. Keep moves each converted original
  into a `HEIC` folder beside the JPG. Delete sends it to the Recycle Bin (my call: nothing is removed for good, and a bad
  JPG can still be undone).
- With Commander mode off, the page is upstream's and every device uses the shared folder; the per-device values stay saved
  and come back with the mode.
- Forget on a device also drops its per-device values.

## Rules

- Applies to files that were asked about (Accept) and to files taken without asking from a trusted device.
- Conversion runs on the background executor after the transfer finished, over every `.heic` / `.heif` among the arrived
  paths, inside folders too. JPEG quality 95, EXIF kept (date, camera, place), the picture upright. A name already taken gets
  " (2)" (`rf_convert::write_new`). A missing folder is created.
- A file Windows cannot decode (no "HEIF Image Extensions") stays as it is, untouched, and one line in the log says why;
  the arrival toast still shows.
- Only after a JPG was written is its original moved or deleted.

## Approaches

1. **(chosen) A hook in rf-nearby.** `NearbyListener` gets a default method `inbox_for(&self, peer_id) -> Option<String>`
   (default `None`); `transfer.rs` uses it for files taken without asking. The app answers asked offers with the device folder
   itself (`ferry.rs` `answer`). No file moves after the fact; the macOS app's listener keeps compiling (default method).
2. Receive into the shared folder, then move the arrived paths into the device folder on `finished`. No change in a shared
   crate, but a slow copy across drives, a second "arrived" place, and the toast pointing at the wrong folder.
3. A per-device map inside rf-nearby's `Config`. Changes a struct the macOS bridge builds: rejected.

## Where the code goes

- `rf-settings`: `commander_ferry_devices: BTreeMap<String, CommanderFerryDevice>` keyed by device id
  (`inbox: String`, `heic_to_jpg: bool`, `delete_heic: bool`), off/empty by default; placed in `settings_spec.rs`.
- New fork file `crates/rf-app/src/commander_ferry.rs`: the per-device rows, `inbox_for(device, settings)`, and the
  conversion job. `ferry.rs` holds only short `// fork` hooks (Receiving / answer destination, Finished → conversion, Forget,
  the trusted-device card). `rf-nearby` gets the one default method and its one call.
- UI text in Turkish with English in `i18n_en.rs`.

## Not in scope

- Other formats (AVIF, DNG...), per-device conversion for non-trusted devices, changing what the sender sends.
