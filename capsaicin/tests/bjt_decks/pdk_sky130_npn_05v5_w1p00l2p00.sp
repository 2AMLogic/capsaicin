* SKY130 TT npn_05v5_W1p00L2p00 at forward bias
* SPDX-License-Identifier: MIT
* freq: 1e8 1e9
.options reltol=1e-9 abstol=1e-18 vntol=1e-12 gmin=1e-30
.include "$CAPSAICIN_PDK_SKY130/models/corners/tt/nonfet.spice"
.include "$CAPSAICIN_PDK_SKY130/cells/npn_05v5/sky130_fd_pr__npn_05v5__t.corner.spice"
vc c 0 dc 1
vb b 0 dc 0.72 ac 1
x1 c b 0 0 sky130_fd_pr__npn_05v5_W1p00L2p00
.end
