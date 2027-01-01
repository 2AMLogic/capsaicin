* rf_nfet_20v0_nvt_withptap_iso: written by update_cells.py; do not edit by hand
.lib "$CAPSAICIN_PDK_SKY130/models/sky130.lib.spice" tt
.include "$CAPSAICIN_PDK_SKY130/cells/nfet_20v0/sky130_fd_pr__nfet_20v0__tt_discrete.corner.spice"
.include "$CAPSAICIN_PDK_SKY130/cells/nfet_20v0_nvt/sky130_fd_pr__nfet_20v0_nvt__tt_discrete.corner.spice"
.include "$CAPSAICIN_PDK_SKY130/cells/rf_nfet_20v0_nvt_withptap_iso/sky130_fd_pr__rf_nfet_20v0_nvt_withptap_iso.spice"
.temp 27
.options reltol=1e-9 abstol=1e-14 vntol=1e-12
v0 dw_n2476_n1400# 0 0
v1 a_n700_n800# 0 0
v2 a_1000_0# 0 0
v3 a_n826_0# 0 0
v4 subs 0 0
* point: 1 5 0 0 0
* point: 10 5 0 0 0
* point: 20 10 0 0 0
* point: 10 0 0 0 0
* point: 10 5 0 0 -5
* point: 10 5 0 1 0
* point: 0 5 1 1 0
* point: -0.5 5 0 0 0
