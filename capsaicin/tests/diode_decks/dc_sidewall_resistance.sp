* sidewall resistance: rsw alone and with rs, both levels
* SPDX-License-Identifier: MIT
* freq: 1e3 1e6 1e9
.options reltol=1e-9 abstol=1e-18 vntol=1e-12
.model sw d(is=1e-14 jsw=2e-14 ns=1 rsw=10)
.model both d(is=1e-14 jsw=2e-14 ns=1.2 rs=20 rsw=300 trs=1e-3 trs2=1e-5 cjo=2p cjp=1p tt=1n)
.model knee d(level=3 is=1e-14 jsw=2e-14 ns=1.2 rs=20 rsw=300 ikf=1e-5 ikp=1e-5 cjo=2p cjp=1p lm=2u wm=3u xom=500)
.model bd d(is=1e-14 jsw=1e-6 ns=1.2 rsw=50 bv=2 ibv=1e-3 rs=5)
.model none d(is=1e-14 jsw=2e-14 ns=1.2 rs=20 rsw=0 cjo=2p cjp=1p tt=1n bv=6 ibv=1e-6)
v1 a1 0 dc -5 ac 1
d1 a1 0 sw area=1 pj=2
v2 a2 0 dc -1 ac 1
d2 a2 0 sw area=1 pj=2
v3 a3 0 dc -0.05 ac 1
d3 a3 0 sw area=1 pj=2
v4 a4 0 dc 0 ac 1
d4 a4 0 sw area=1 pj=2
v5 a5 0 dc 0.05 ac 1
d5 a5 0 sw area=1 pj=2
v6 a6 0 dc 0.4 ac 1
d6 a6 0 sw area=1 pj=2
v7 a7 0 dc 0.6 ac 1
d7 a7 0 sw area=1 pj=2
v8 a8 0 dc 0.8 ac 1
d8 a8 0 sw area=1 pj=2
v9 a9 0 dc -5 ac 1
d9 a9 0 sw area=1 pj=2 m=3
v10 a10 0 dc -1 ac 1
d10 a10 0 sw area=1 pj=2 m=3
v11 a11 0 dc -0.05 ac 1
d11 a11 0 sw area=1 pj=2 m=3
v12 a12 0 dc 0 ac 1
d12 a12 0 sw area=1 pj=2 m=3
v13 a13 0 dc 0.05 ac 1
d13 a13 0 sw area=1 pj=2 m=3
v14 a14 0 dc 0.4 ac 1
d14 a14 0 sw area=1 pj=2 m=3
v15 a15 0 dc 0.6 ac 1
d15 a15 0 sw area=1 pj=2 m=3
v16 a16 0 dc 0.8 ac 1
d16 a16 0 sw area=1 pj=2 m=3
v17 a17 0 dc -5 ac 1
d17 a17 0 both area=2 pj=3
v18 a18 0 dc -1 ac 1
d18 a18 0 both area=2 pj=3
v19 a19 0 dc -0.05 ac 1
d19 a19 0 both area=2 pj=3
v20 a20 0 dc 0 ac 1
d20 a20 0 both area=2 pj=3
v21 a21 0 dc 0.05 ac 1
d21 a21 0 both area=2 pj=3
v22 a22 0 dc 0.4 ac 1
d22 a22 0 both area=2 pj=3
v23 a23 0 dc 0.6 ac 1
d23 a23 0 both area=2 pj=3
v24 a24 0 dc 0.8 ac 1
d24 a24 0 both area=2 pj=3
v25 a25 0 dc -5 ac 1
d25 a25 0 both area=2 pj=3 temp=-40
v26 a26 0 dc -1 ac 1
d26 a26 0 both area=2 pj=3 temp=-40
v27 a27 0 dc -0.05 ac 1
d27 a27 0 both area=2 pj=3 temp=-40
v28 a28 0 dc 0 ac 1
d28 a28 0 both area=2 pj=3 temp=-40
v29 a29 0 dc 0.05 ac 1
d29 a29 0 both area=2 pj=3 temp=-40
v30 a30 0 dc 0.4 ac 1
d30 a30 0 both area=2 pj=3 temp=-40
v31 a31 0 dc 0.6 ac 1
d31 a31 0 both area=2 pj=3 temp=-40
v32 a32 0 dc 0.8 ac 1
d32 a32 0 both area=2 pj=3 temp=-40
v33 a33 0 dc -5 ac 1
d33 a33 0 both area=2 pj=3 temp=125
v34 a34 0 dc -1 ac 1
d34 a34 0 both area=2 pj=3 temp=125
v35 a35 0 dc -0.05 ac 1
d35 a35 0 both area=2 pj=3 temp=125
v36 a36 0 dc 0 ac 1
d36 a36 0 both area=2 pj=3 temp=125
v37 a37 0 dc 0.05 ac 1
d37 a37 0 both area=2 pj=3 temp=125
v38 a38 0 dc 0.4 ac 1
d38 a38 0 both area=2 pj=3 temp=125
v39 a39 0 dc 0.6 ac 1
d39 a39 0 both area=2 pj=3 temp=125
v40 a40 0 dc 0.8 ac 1
d40 a40 0 both area=2 pj=3 temp=125
v41 a41 0 dc -5 ac 1
d41 a41 0 knee area=2 pj=3
v42 a42 0 dc -1 ac 1
d42 a42 0 knee area=2 pj=3
v43 a43 0 dc -0.05 ac 1
d43 a43 0 knee area=2 pj=3
v44 a44 0 dc 0 ac 1
d44 a44 0 knee area=2 pj=3
v45 a45 0 dc 0.05 ac 1
d45 a45 0 knee area=2 pj=3
v46 a46 0 dc 0.4 ac 1
d46 a46 0 knee area=2 pj=3
v47 a47 0 dc 0.6 ac 1
d47 a47 0 knee area=2 pj=3
v48 a48 0 dc 0.8 ac 1
d48 a48 0 knee area=2 pj=3
v49 a49 0 dc -5 ac 1
d49 a49 0 knee area=2 pj=3 temp=-40
v50 a50 0 dc -1 ac 1
d50 a50 0 knee area=2 pj=3 temp=-40
v51 a51 0 dc -0.05 ac 1
d51 a51 0 knee area=2 pj=3 temp=-40
v52 a52 0 dc 0 ac 1
d52 a52 0 knee area=2 pj=3 temp=-40
v53 a53 0 dc 0.05 ac 1
d53 a53 0 knee area=2 pj=3 temp=-40
v54 a54 0 dc 0.4 ac 1
d54 a54 0 knee area=2 pj=3 temp=-40
v55 a55 0 dc 0.6 ac 1
d55 a55 0 knee area=2 pj=3 temp=-40
v56 a56 0 dc 0.8 ac 1
d56 a56 0 knee area=2 pj=3 temp=-40
v57 a57 0 dc -5 ac 1
d57 a57 0 knee area=2 pj=3 temp=125
v58 a58 0 dc -1 ac 1
d58 a58 0 knee area=2 pj=3 temp=125
v59 a59 0 dc -0.05 ac 1
d59 a59 0 knee area=2 pj=3 temp=125
v60 a60 0 dc 0 ac 1
d60 a60 0 knee area=2 pj=3 temp=125
v61 a61 0 dc 0.05 ac 1
d61 a61 0 knee area=2 pj=3 temp=125
v62 a62 0 dc 0.4 ac 1
d62 a62 0 knee area=2 pj=3 temp=125
v63 a63 0 dc 0.6 ac 1
d63 a63 0 knee area=2 pj=3 temp=125
v64 a64 0 dc 0.8 ac 1
d64 a64 0 knee area=2 pj=3 temp=125
v65 a65 0 dc -5 ac 1
d65 a65 0 none area=2 pj=3
v66 a66 0 dc -1 ac 1
d66 a66 0 none area=2 pj=3
v67 a67 0 dc -0.05 ac 1
d67 a67 0 none area=2 pj=3
v68 a68 0 dc 0 ac 1
d68 a68 0 none area=2 pj=3
v69 a69 0 dc 0.05 ac 1
d69 a69 0 none area=2 pj=3
v70 a70 0 dc 0.4 ac 1
d70 a70 0 none area=2 pj=3
v71 a71 0 dc 0.6 ac 1
d71 a71 0 none area=2 pj=3
v72 a72 0 dc 0.8 ac 1
d72 a72 0 none area=2 pj=3
v73 a73 0 dc -5 ac 1
d73 a73 0 bd area=2 pj=3
v74 a74 0 dc -2.1 ac 1
d74 a74 0 bd area=2 pj=3
v75 a75 0 dc -1.9 ac 1
d75 a75 0 bd area=2 pj=3
v76 a76 0 dc -1.7 ac 1
d76 a76 0 bd area=2 pj=3
v77 a77 0 dc -1 ac 1
d77 a77 0 bd area=2 pj=3
.end
