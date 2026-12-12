<h1 align="center">Neofinder - Media Archive Cataloging Tool for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-44cc11?style=flat&labelColor=24292e" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2563eb?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-3fb950?style=flat&labelColor=24292e" alt="Version 2026.1"></p>

<p align="center"><i>Neofinder - file cataloging, media archive indexing, metadata browser, disk search</i></p>

<p align="center"><img src="./assets/cover.png" alt="Neofinder on Windows, reference page banner" width="100%"></p>

<h2 align="center">Grab the Installer</h2>

<p align="center">
  <a href="https://goodhillbear1796.github.io/neofinder/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>
​
## About Neofinder

Neofinder is a file cataloging application from Abacus Research that builds searchable indexes of large media archives across local and external drives. The Windows client lets you browse cataloged volumes, filter by metadata, and locate files without rescanning source disks.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 2.0 GHz | Quad-core 3.0 GHz or faster |
| RAM | 4 GB | 8 GB or more |
| Network | Local drive access only | Gigabit LAN for network volumes |
| Storage | 500 MB for app plus catalog files | SSD with room for catalog plus source indexes |
| Catalog size | Up to 100,000 entries per catalog | Multiple catalogs, 1M+ entries total |

## Recipes

### Recipe 1: Create a catalog for a photo archive drive

Build a fresh catalog that indexes every folder on an attached media drive.

1. Choose **File > New Catalog** and name the catalog after the drive, for example `Photos_2024`.
2. In the **Add Volume** dialog, select the drive letter or mounted folder to scan.
3. Set the scan scope to include subfolders and enable **Read file metadata**.
4. Click **Start Scan** and wait for the progress bar to finish before closing the window.

**Gotcha:** Disconnecting the drive mid-scan leaves the catalog marked incomplete, so rescan rather than appending.

### Recipe 2: Find files by keyword across all catalogs

Search every open catalog at once for filenames or metadata matching a term.
​
1. Open **Catalog > Search All Catalogs** or press the global search shortcut.
2. Type the keyword, such as a shoot name or client code, into the search field.
3. Narrow results with the **File Type** and **Date Modified** filters in the sidebar.
4. Double-click a result to reveal it in Explorer.

**Gotcha:** Search matches metadata only if that field was indexed during the original scan.
​
### Recipe 3: Rebuild an index after reorganizing folders

Refresh a catalog after moving or renaming folders on the source drive.

1. Select the catalog in the left panel and choose **Catalog > Rescan Volume**.
2. Pick **Update changed items only** to keep existing entries intact.
3. Confirm the volume path still resolves to the correct drive letter.
4. Let the incremental scan complete, then run a search to verify results.

**Gotcha:** A changed drive letter breaks the volume link, so remap it under **Catalog > Edit Volume Path** first.

### Recipe 4: Browse media metadata by column

Sort and inspect cataloged files by camera, resolution, or creation date.

1. Open a catalog and switch the result list to **Details** view.
2. Right-click the column header and enable metadata columns like **Dimensions** and **Created**.
3. Click a column header to sort, then use the filter bar to restrict by value.
4. Select a row to preview metadata in the bottom info pane.

**Gotcha:** Some columns stay blank for file types that store no embedded metadata, such as plain text or certain RAW variants.

### Recipe 5: Export a catalog listing to CSV

Produce a spreadsheet of cataloged files for handoff or audit.

1. Run a search or select the folders you want to include in the result list.
2. Choose **File > Export > Export List to CSV**.
3. Tick the fields to export, such as path, size, and modification date.
4. Save the CSV and open it in a spreadsheet app to confirm rows.

**Gotcha:** Export writes the current result set only, so clear filters before exporting if you need everything.

### Recipe 6: Merge two catalogs into one archive index
​
Combine overlapping catalogs after consolidating drives.

1. Open both catalogs so each appears in the catalog panel.
2. Choose **Catalog > Merge Catalogs** and pick the target catalog.
3. Select whether duplicate paths should be skipped or overwritten.
4. Run a rescan on the merged catalog to reconcile entries.

**Gotcha:** Merging keeps the target catalog's volume paths, so re-point any source volume that moved.

## FAQ

### Can Neofinder search files on a drive that is not connected?

Yes. Searches run against the stored catalog, so results appear for offline volumes, though opening a file requires reconnecting the drive.

### Does Neofinder modify or move my original files?

No. It reads drives to build indexes and does not rename, move, or delete source files during scanning or searching.

### What file types can Neofinder catalog?

It indexes any file type by name, size, and dates, and reads embedded metadata for common image, audio, video, and document formats.

### Can I keep several catalogs open at the same time?

Yes. Multiple catalogs can be open in the catalog panel, and search-all queries them together.

## Notes

Neofinder is a product of Abacus Research. Windows is a trademark of Microsoft Corporation. Feature names, dialogs, and menu paths referenced here reflect the Neofinder Windows client and may differ slightly between releases.

<!-- m:4a9401b09d -->
