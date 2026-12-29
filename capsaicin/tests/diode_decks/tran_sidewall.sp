* switching of a sidewall behind its own resistance, as two plain diodes
* SPDX-License-Identifier: MIT
* The oracle's own `rsw` model does not integrate the sidewall's charge in a
* transient run, so it runs the two junctions as separate diodes. The deck
* `tran_sidewall.rsw` is the same circuit with `rsw` on one card.
.options reltol=1e-6 vntol=1e-9 abstol=1e-12
v1 in 0 dc 0 pulse(-4 3 20n 5n 5n 200n 500n)
r1 in c 1k
db c 0 bottom area=2
ds c 0 side area=3
.model bottom d(is=1e-14 rs=50 cjo=2p tt=20n)
.model side d(is=1e-13 n=1.2 rs=200 cjo=4p m=0.33)
.tran 2n 600n 0 0.5n
.end
