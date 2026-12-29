* sky130: the unmodified pnp_05v5_W0p68L0p68 card
* SPDX-License-Identifier: MIT
* freq: 1e6
.options reltol=1e-9 abstol=1e-18 vntol=1e-12 gmin=1e-30
.include "$CAPSAICIN_PDK_SKY130/models/corners/tt/nonfet.spice"
.include "$CAPSAICIN_PDK_SKY130/cells/pnp_05v5/sky130_fd_pr__pnp_05v5_W0p68L0p68.model.spice"
vc1 c1 0 dc -2 ac 1
vb1 b1 0 dc -0.55 ac 0
x1 c1 b1 0 0 sky130_fd_pr__pnp_05v5_W0p68L0p68
vc2 c2 0 dc -2 ac 0
vb2 b2 0 dc -0.55 ac 1
x2 c2 b2 0 0 sky130_fd_pr__pnp_05v5_W0p68L0p68
vc3 c3 0 dc -2 ac 1
vb3 b3 0 dc -0.65 ac 0
x3 c3 b3 0 0 sky130_fd_pr__pnp_05v5_W0p68L0p68
vc4 c4 0 dc -2 ac 0
vb4 b4 0 dc -0.65 ac 1
x4 c4 b4 0 0 sky130_fd_pr__pnp_05v5_W0p68L0p68
vc5 c5 0 dc -2 ac 0
vb5 b5 0 dc -0.75 ac 0
x5 c5 b5 0 0 sky130_fd_pr__pnp_05v5_W0p68L0p68
vc6 c6 0 dc -2 ac 0
vb6 b6 0 dc -0.85 ac 0
x6 c6 b6 0 0 sky130_fd_pr__pnp_05v5_W0p68L0p68
vc7 c7 0 dc -0.05 ac 0
vb7 b7 0 dc -0.75 ac 0
x7 c7 b7 0 0 sky130_fd_pr__pnp_05v5_W0p68L0p68
vc8 c8 0 dc -0 ac 0
vb8 b8 0 dc -0.7 ac 0
x8 c8 b8 0 0 sky130_fd_pr__pnp_05v5_W0p68L0p68
vc9 c9 0 dc 0.75 ac 0
vb9 b9 0 dc -0 ac 0
x9 c9 b9 0 0 sky130_fd_pr__pnp_05v5_W0p68L0p68
vc10 c10 0 dc 0.9 ac 0
vb10 b10 0 dc -0 ac 0
x10 c10 b10 0 0 sky130_fd_pr__pnp_05v5_W0p68L0p68
vc11 c11 0 dc -1 ac 1
vb11 b11 0 dc -0 ac 0
x11 c11 b11 0 0 sky130_fd_pr__pnp_05v5_W0p68L0p68
vc12 c12 0 dc -1 ac 0
vb12 b12 0 dc -0 ac 1
x12 c12 b12 0 0 sky130_fd_pr__pnp_05v5_W0p68L0p68
vc13 c13 0 dc -1 ac 1
vb13 b13 0 dc 0.5 ac 0
x13 c13 b13 0 0 sky130_fd_pr__pnp_05v5_W0p68L0p68
vc14 c14 0 dc -1 ac 0
vb14 b14 0 dc 0.5 ac 1
x14 c14 b14 0 0 sky130_fd_pr__pnp_05v5_W0p68L0p68
vc15 c15 0 dc -2 ac 0
vb15 b15 0 dc -1 ac 0
x15 c15 b15 0 0 sky130_fd_pr__pnp_05v5_W0p68L0p68
vc16 c16 0 dc -0.05 ac 1
vb16 b16 0 dc -0.55 ac 0
x16 c16 b16 0 0 sky130_fd_pr__pnp_05v5_W0p68L0p68
vc17 c17 0 dc -0.05 ac 0
vb17 b17 0 dc -0.55 ac 1
x17 c17 b17 0 0 sky130_fd_pr__pnp_05v5_W0p68L0p68
vc18 c18 0 dc 0.55 ac 1
vb18 b18 0 dc -0 ac 0
x18 c18 b18 0 0 sky130_fd_pr__pnp_05v5_W0p68L0p68
vc19 c19 0 dc 0.55 ac 0
vb19 b19 0 dc -0 ac 1
x19 c19 b19 0 0 sky130_fd_pr__pnp_05v5_W0p68L0p68
.end
