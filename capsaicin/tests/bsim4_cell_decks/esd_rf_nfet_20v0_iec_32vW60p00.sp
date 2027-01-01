* esd_rf_nfet_20v0_iec_32vW60p00: written by update_cells.py; do not edit by hand
.lib "$CAPSAICIN_PDK_SKY130/models/sky130.lib.spice" tt
.include "$CAPSAICIN_PDK_SKY130/cells/nfet_20v0/sky130_fd_pr__nfet_20v0__tt_discrete.corner.spice"
.include "$CAPSAICIN_PDK_SKY130/cells/nfet_20v0_nvt/sky130_fd_pr__nfet_20v0_nvt__tt_discrete.corner.spice"
.include "$CAPSAICIN_PDK_SKY130/cells/esd_rf_nfet_20v0_iec/sky130_fd_pr__esd_rf_nfet_20v0_iec_32vW60p00.spice"
.temp 27
.options reltol=1e-9 abstol=1e-14 vntol=1e-12
v0 dw_n700_n714# 0 0
v4 subs 0 0
* point: 1 0
* point: 5 0
* point: 10 0
* point: 20 0
* point: -0.5 0
* point: 10 -5
