* rf_pfet_20v0_withptap: written by update_cells.py; do not edit by hand
.lib "$CAPSAICIN_PDK_SKY130/models/sky130.lib.spice" tt
.include "$CAPSAICIN_PDK_SKY130/cells/pfet_20v0/sky130_fd_pr__pfet_20v0__tt_discrete.corner.spice"
.include "$CAPSAICIN_PDK_SKY130/cells/rf_pfet_20v0_withptap/sky130_fd_pr__rf_pfet_20v0_withptap.spice"
.temp 27
.options reltol=1e-9 abstol=1e-14 vntol=1e-12
v0 subs 0 0
v1 a_n600_n800# 0 0
v2 a_750_0# 0 0
v3 a_n658_0# 0 0
v4 dw_n1298_n1522# 0 0
* point: -1 -5 0 0 0
* point: -10 -5 0 0 0
* point: -20 -10 0 0 0
* point: -10 0 0 0 0
* point: -10 -5 0 0 5
* point: -10 -5 0 -1 0
* point: 0 -5 -1 -1 0
* point: 0.5 -5 0 0 0
