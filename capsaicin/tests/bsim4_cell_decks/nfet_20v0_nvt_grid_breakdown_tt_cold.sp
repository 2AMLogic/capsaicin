* nfet_20v0_nvt_grid_breakdown_tt_cold: written by update_cells.py; do not edit by hand
.lib "$CAPSAICIN_PDK_SKY130/models/sky130.lib.spice" tt
.include "$CAPSAICIN_PDK_SKY130/cells/nfet_20v0/sky130_fd_pr__nfet_20v0__tt_discrete.corner.spice"
.include "$CAPSAICIN_PDK_SKY130/cells/nfet_20v0_nvt/sky130_fd_pr__nfet_20v0_nvt__tt_discrete.corner.spice"
.temp -40
.options reltol=1e-9 abstol=1e-14 vntol=1e-12
x1 d g 0 b sky130_fd_pr__nfet_20v0_nvt
vd d 0 0
vg g 0 0
vb b 0 0
* point: 20 0 -20
