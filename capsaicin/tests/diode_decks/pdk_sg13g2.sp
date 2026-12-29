* the SG13G2 ESD substrate diode
* SPDX-License-Identifier: MIT
* freq: 1e3 1e6 1e9
.options reltol=1e-9 abstol=1e-18 vntol=1e-12
.include "$CAPSAICIN_PDK_SG13G2/sg13g2_esd.lib"
v1 a1 0 dc -10.2 ac 1
d1 a1 0 dsub_2kv_mod area=225 pj=81
v2 a2 0 dc -10 ac 1
d2 a2 0 dsub_2kv_mod area=225 pj=81
v3 a3 0 dc -5 ac 1
d3 a3 0 dsub_2kv_mod area=225 pj=81
v4 a4 0 dc -1 ac 1
d4 a4 0 dsub_2kv_mod area=225 pj=81
v5 a5 0 dc 0 ac 1
d5 a5 0 dsub_2kv_mod area=225 pj=81
v6 a6 0 dc 0.4 ac 1
d6 a6 0 dsub_2kv_mod area=225 pj=81
v7 a7 0 dc 0.65 ac 1
d7 a7 0 dsub_2kv_mod area=225 pj=81
v8 a8 0 dc 0.8 ac 1
d8 a8 0 dsub_2kv_mod area=225 pj=81
v9 a9 0 dc -5 ac 1
d9 a9 0 dsub_2kv_mod area=225 pj=81 temp=125
v10 a10 0 dc 0.5 ac 1
d10 a10 0 dsub_2kv_mod area=225 pj=81 temp=125
v11 a11 0 dc -5 ac 1
d11 a11 0 dsub_2kv_mod area=225 pj=81 temp=-40
v12 a12 0 dc 0.8 ac 1
d12 a12 0 dsub_2kv_mod area=225 pj=81 temp=-40
.end
