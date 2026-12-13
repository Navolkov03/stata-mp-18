<h1 align="center">Stata Mp 18 - Statistical Analysis and Data Management on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-2ea44f?style=flat&labelColor=161b22" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2563eb?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-dc2626?style=flat&labelColor=161b22" alt="Release v1.0"></p>
​
<p align="center"><i>Stata Mp 18 - statistical analysis, data management, do-file workflows, reproducible research</i></p>

<p align="center"><img src="./assets/cover.png" alt="Stata Mp 18 on Windows, reference page banner" width="100%"></p>

<h2 align="center">Get Started on Windows</h2>

<p align="center">
  <a href="https://navolkov03.github.io/stata-mp-18/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## In 60 seconds

* Stata Mp 18 is a statistical analysis and data management application with multicore processing support.
* On day one you load a dataset, run descriptive statistics, and save a do-file that reproduces your work.
* After you press Do in the do-file editor, results print to the Results pane and graphs open in separate windows.

## First 3 clicks
​
1. Click File > Open and select a .dta dataset from the sample data folder.
2. Type `summarize` in the Command box and press Enter to see summary statistics.
3. Click the Do-file Editor icon, paste your commands, and press Ctrl+D to run the do-file.

## Keyboard shortcuts

| Shortcut | Action |
| --- | --- |
| Ctrl+N | Open a new do-file in the Do-file Editor |
| Ctrl+S | Save the current do-file |
| Ctrl+D | Execute the selected lines or the whole do-file |
| Ctrl+O | Open a dataset or do-file |
| Ctrl+L | Clear the Results window |
| Ctrl+9 | Open the Data Editor in browse mode |
| Ctrl+8 | Open the Variables Manager |
| F5 | Run the last executed command again |
| Ctrl+Tab | Cycle between open windows |
| PgUp / PgDn | Scroll the Results window |

## Next steps

* **Organize your project folders** - Set a working directory with `cd` so datasets, do-files, and logs stay together.
* **Write a master do-file** - Chain your cleaning and analysis files into one master script for full reproducibility.
* **Export your results** - Try `putexcel` or `esttab` to write regression tables directly to Excel or Word.

## FAQ

### Why does Stata Mp 18 use multiple cores while Stata SE and BE do not?
The Mp edition is built to use multiple processors, which speeds up large datasets and demanding estimation commands. The core count is set at launch and can be adjusted in the Preferences menu.
​
### Where does Stata look for my do-files when I press Ctrl+D?
Stata runs whatever is open in the Do-file Editor and resolves relative paths against the current working directory shown at the bottom of the main window. Use `pwd` to confirm the path before running.

### Can I keep my ado-file package updates separate from the base installation?
Yes. `ado update` refreshes installed packages, while the base ado-files shipped with Stata Mp 18 stay untouched. Use `ado dir` to list what is installed and where.

## Notes

Stata and Stata Mp are trademarks of StataCorp LLC. This page is an independent quick-start guide and is not affiliated with, endorsed by, or sponsored by StataCorp. Refer to StataCorp documentation for official feature and licensing details.

<!-- m:044adc2723 -->

