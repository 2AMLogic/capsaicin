* level 1: emission, high injection, series resistance, area, multiplicity
* SPDX-License-Identifier: MIT
* freq: 1e3 1e6 1e9
.options reltol=1e-9 abstol=1e-18 vntol=1e-12
.model plain d(is=1e-14 n=1)
.model emit d(js=2e-15 n=1.3)
.model knee d(is=1e-14 ik=1e-3 ikr=2e-14)
.model res d(is=1e-14 rs=25 ikf=5e-3)
.model dflt d(level=1)
v1 a1 0 dc -20 ac 1
d1 a1 0 plain
v2 a2 0 dc -2 ac 1
d2 a2 0 plain
v3 a3 0 dc -0.1 ac 1
d3 a3 0 plain
v4 a4 0 dc -0.05 ac 1
d4 a4 0 plain
v5 a5 0 dc 0 ac 1
d5 a5 0 plain
v6 a6 0 dc 0.2 ac 1
d6 a6 0 plain
v7 a7 0 dc 0.5 ac 1
d7 a7 0 plain
v8 a8 0 dc 0.65 ac 1
d8 a8 0 plain
v9 a9 0 dc 0.8 ac 1
d9 a9 0 plain
v10 a10 0 dc 1 ac 1
d10 a10 0 plain
v11 a11 0 dc -20 ac 1
d11 a11 0 emit area=3 m=2
v12 a12 0 dc -2 ac 1
d12 a12 0 emit area=3 m=2
v13 a13 0 dc -0.1 ac 1
d13 a13 0 emit area=3 m=2
v14 a14 0 dc -0.05 ac 1
d14 a14 0 emit area=3 m=2
v15 a15 0 dc 0 ac 1
d15 a15 0 emit area=3 m=2
v16 a16 0 dc 0.2 ac 1
d16 a16 0 emit area=3 m=2
v17 a17 0 dc 0.5 ac 1
d17 a17 0 emit area=3 m=2
v18 a18 0 dc 0.65 ac 1
d18 a18 0 emit area=3 m=2
v19 a19 0 dc 0.8 ac 1
d19 a19 0 emit area=3 m=2
v20 a20 0 dc 1 ac 1
d20 a20 0 emit area=3 m=2
v21 a21 0 dc -20 ac 1
d21 a21 0 knee
v22 a22 0 dc -2 ac 1
d22 a22 0 knee
v23 a23 0 dc -0.1 ac 1
d23 a23 0 knee
v24 a24 0 dc -0.05 ac 1
d24 a24 0 knee
v25 a25 0 dc 0 ac 1
d25 a25 0 knee
v26 a26 0 dc 0.2 ac 1
d26 a26 0 knee
v27 a27 0 dc 0.5 ac 1
d27 a27 0 knee
v28 a28 0 dc 0.65 ac 1
d28 a28 0 knee
v29 a29 0 dc 0.8 ac 1
d29 a29 0 knee
v30 a30 0 dc 1 ac 1
d30 a30 0 knee
v31 a31 0 dc -2 ac 1
d31 a31 0 knee area=2.5 m=3
v32 a32 0 dc 0.8 ac 1
d32 a32 0 knee area=2.5 m=3
v33 a33 0 dc -20 ac 1
d33 a33 0 res
v34 a34 0 dc -2 ac 1
d34 a34 0 res
v35 a35 0 dc -0.1 ac 1
d35 a35 0 res
v36 a36 0 dc -0.05 ac 1
d36 a36 0 res
v37 a37 0 dc 0 ac 1
d37 a37 0 res
v38 a38 0 dc 0.2 ac 1
d38 a38 0 res
v39 a39 0 dc 0.5 ac 1
d39 a39 0 res
v40 a40 0 dc 0.65 ac 1
d40 a40 0 res
v41 a41 0 dc 0.8 ac 1
d41 a41 0 res
v42 a42 0 dc 1 ac 1
d42 a42 0 res
v43 a43 0 dc 2 ac 1
d43 a43 0 res
v44 a44 0 dc 5 ac 1
d44 a44 0 res
v45 a45 0 dc -1 ac 1
d45 a45 0 res area=4 m=3
v46 a46 0 dc 0.7 ac 1
d46 a46 0 res area=4 m=3
v47 a47 0 dc 2 ac 1
d47 a47 0 res area=4 m=3
v48 a48 0 dc 0.6 ac 1
d48 a48 0 dflt
.end
