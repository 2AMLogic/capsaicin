* SKY130 TT npn_11v0_W1p00L1p00 at forward bias
* SPDX-License-Identifier: MIT
* freq: 1e8 1e9
.options reltol=1e-9 abstol=1e-18 vntol=1e-12 gmin=1e-30
.include "$CAPSAICIN_PDK_SKY130/models/corners/tt/nonfet.spice"
.include "$CAPSAICIN_PDK_SKY130/cells/npn_05v5/sky130_fd_pr__npn_05v5__t.corner.spice"
* npn-card: $CAPSAICIN_PDK_SKY130/cells/npn_11v0/sky130_fd_pr__npn_11v0_W1p00L1p00.model.spice
vc c 0 dc 1
vb b 0 dc 0.72 ac 1
q1 c b 0 0 sky130_fd_pr__npn_11v0_W1p00L1p00__base
.end
