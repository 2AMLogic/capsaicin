* rsw on a card without ns: the DC current is that of one shared junction
* SPDX-License-Identifier: MIT
.options reltol=1e-9 abstol=1e-18 vntol=1e-12
.model m1 d(is=1e-14 jsw=2e-14 rsw=10)
v1 a1 0 dc 0.5
d1 a1 0 m1 area=1 pj=2
v2 a2 0 dc 0.6
d2 a2 0 m1 area=1 pj=2
.end
