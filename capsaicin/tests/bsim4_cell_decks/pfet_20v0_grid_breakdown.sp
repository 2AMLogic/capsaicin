* pfet_20v0_grid_breakdown: written by update_cells.py; do not edit by hand
.lib "$CAPSAICIN_PDK_SKY130/models/sky130.lib.spice" tt
.include "$CAPSAICIN_PDK_SKY130/cells/pfet_20v0/sky130_fd_pr__pfet_20v0__tt_discrete.corner.spice"
.temp 27
.options reltol=1e-9 abstol=1e-14 vntol=1e-12
x1 d g 0 b sky130_fd_pr__pfet_20v0
vd d 0 0
vg g 0 0
vb b 0 0
* point: -15 -1.66667 20
* point: -20 -20 20
* point: -5 -10 20
* point: -20 -10 12
