* Gate overlap, fringing and junction capacitance of overlap cards by AC analysis at 1 MHz.
* reltol: 1e-3
* C[i][j] = -imag(i(v<i>_<device><j>)) / (2 pi f), the source of terminal j excited.
.model explicit nmos level=54 vth0=0.4 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.5 k2=0 lpe0=0 lpeb=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 paramchk=0 version=4.5 cgso=2e-10 cgdo=3e-10 cgbo=4e-10 cgsl=1.5e-10 cgdl=2.5e-10 ckappas=0.6 ckappad=0.9 cf=1e-10
.model defaults nmos level=54 vth0=0.4 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.5 k2=0 lpe0=0 lpeb=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 paramchk=0 version=4.5 
.model dlc nmos level=54 vth0=0.4 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.5 k2=0 lpe0=0 lpeb=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 paramchk=0 version=4.5 dlc=2e-8 cgsl=1e-10
.model wint nmos level=54 vth0=0.4 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.5 k2=0 lpe0=0 lpeb=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 paramchk=0 version=4.5 wint=2e-8 lint=1e-8 xj=2e-7
.model kappa nmos level=54 vth0=0.4 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.5 k2=0 lpe0=0 lpeb=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 paramchk=0 version=4.5 cgsl=1.5e-10 ckappas=0.001
.model negcomputed nmos level=54 vth0=0.4 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.5 k2=0 lpe0=0 lpeb=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 paramchk=0 version=4.5 dlc=1e-8 cgsl=5e-10 cgdl=5e-10
.model negwritten nmos level=54 vth0=0.4 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.5 k2=0 lpe0=0 lpeb=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 paramchk=0 version=4.5 cgso=-5e-10 cgdo=-3e-10 cgbo=-1e-10 cf=-5e-11 cgsl=-1e-10
.model lbase nmos level=54 vth0=0.4 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.5 k2=0 lpe0=0 lpeb=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 paramchk=0 version=4.5 dlc=1e-8 cgsl=1e-9 cgdl=1e-9 lcgsl=2e-10 lcgdl=3e-10 lcf=1e-9 lckappad=2.4 lckappas=1
.model lxj nmos level=54 vth0=0.4 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.5 k2=0 lpe0=0 lpeb=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 paramchk=0 version=4.5 xj=1.5e-7 lxj=1e-7
.model nopartition nmos level=54 vth0=0.4 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.5 k2=0 lpe0=0 lpeb=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 paramchk=0 version=4.5 xpart=-1 cgso=2e-10 cgdo=3e-10 cgbo=4e-10 cgsl=1.5e-10 cgdl=2.5e-10 ckappas=0.6 ckappad=0.9 cf=1e-10
* device x1 explicit 0 -2 0
m1d d1d g1d s1d b1d explicit w=1u l=1u
vd1d d1d 0 0 ac 1
vg1d g1d 0 -2 ac 0
vs1d s1d 0 0 ac 0
vb1d b1d 0 0 ac 0
m1g d1g g1g s1g b1g explicit w=1u l=1u
vd1g d1g 0 0 ac 0
vg1g g1g 0 -2 ac 1
vs1g s1g 0 0 ac 0
vb1g b1g 0 0 ac 0
m1s d1s g1s s1s b1s explicit w=1u l=1u
vd1s d1s 0 0 ac 0
vg1s g1s 0 -2 ac 0
vs1s s1s 0 0 ac 1
vb1s b1s 0 0 ac 0
m1b d1b g1b s1b b1b explicit w=1u l=1u
vd1b d1b 0 0 ac 0
vg1b g1b 0 -2 ac 0
vs1b s1b 0 0 ac 0
vb1b b1b 0 0 ac 1
* device x2 explicit 0 0 0
m2d d2d g2d s2d b2d explicit w=1u l=1u
vd2d d2d 0 0 ac 1
vg2d g2d 0 0 ac 0
vs2d s2d 0 0 ac 0
vb2d b2d 0 0 ac 0
m2g d2g g2g s2g b2g explicit w=1u l=1u
vd2g d2g 0 0 ac 0
vg2g g2g 0 0 ac 1
vs2g s2g 0 0 ac 0
vb2g b2g 0 0 ac 0
m2s d2s g2s s2s b2s explicit w=1u l=1u
vd2s d2s 0 0 ac 0
vg2s g2s 0 0 ac 0
vs2s s2s 0 0 ac 1
vb2s b2s 0 0 ac 0
m2b d2b g2b s2b b2b explicit w=1u l=1u
vd2b d2b 0 0 ac 0
vg2b g2b 0 0 ac 0
vs2b s2b 0 0 ac 0
vb2b b2b 0 0 ac 1
* device x3 explicit 0 1.2 0
m3d d3d g3d s3d b3d explicit w=1u l=1u
vd3d d3d 0 0 ac 1
vg3d g3d 0 1.2 ac 0
vs3d s3d 0 0 ac 0
vb3d b3d 0 0 ac 0
m3g d3g g3g s3g b3g explicit w=1u l=1u
vd3g d3g 0 0 ac 0
vg3g g3g 0 1.2 ac 1
vs3g s3g 0 0 ac 0
vb3g b3g 0 0 ac 0
m3s d3s g3s s3s b3s explicit w=1u l=1u
vd3s d3s 0 0 ac 0
vg3s g3s 0 1.2 ac 0
vs3s s3s 0 0 ac 1
vb3s b3s 0 0 ac 0
m3b d3b g3b s3b b3b explicit w=1u l=1u
vd3b d3b 0 0 ac 0
vg3b g3b 0 1.2 ac 0
vs3b s3b 0 0 ac 0
vb3b b3b 0 0 ac 1
* device x4 explicit 1.2 1.2 0
m4d d4d g4d s4d b4d explicit w=1u l=1u
vd4d d4d 0 1.2 ac 1
vg4d g4d 0 1.2 ac 0
vs4d s4d 0 0 ac 0
vb4d b4d 0 0 ac 0
m4g d4g g4g s4g b4g explicit w=1u l=1u
vd4g d4g 0 1.2 ac 0
vg4g g4g 0 1.2 ac 1
vs4g s4g 0 0 ac 0
vb4g b4g 0 0 ac 0
m4s d4s g4s s4s b4s explicit w=1u l=1u
vd4s d4s 0 1.2 ac 0
vg4s g4s 0 1.2 ac 0
vs4s s4s 0 0 ac 1
vb4s b4s 0 0 ac 0
m4b d4b g4b s4b b4b explicit w=1u l=1u
vd4b d4b 0 1.2 ac 0
vg4b g4b 0 1.2 ac 0
vs4b s4b 0 0 ac 0
vb4b b4b 0 0 ac 1
* device x5 explicit 0.05 1 -0.5
m5d d5d g5d s5d b5d explicit w=1u l=1u
vd5d d5d 0 0.05 ac 1
vg5d g5d 0 1 ac 0
vs5d s5d 0 0 ac 0
vb5d b5d 0 -0.5 ac 0
m5g d5g g5g s5g b5g explicit w=1u l=1u
vd5g d5g 0 0.05 ac 0
vg5g g5g 0 1 ac 1
vs5g s5g 0 0 ac 0
vb5g b5g 0 -0.5 ac 0
m5s d5s g5s s5s b5s explicit w=1u l=1u
vd5s d5s 0 0.05 ac 0
vg5s g5s 0 1 ac 0
vs5s s5s 0 0 ac 1
vb5s b5s 0 -0.5 ac 0
m5b d5b g5b s5b b5b explicit w=1u l=1u
vd5b d5b 0 0.05 ac 0
vg5b g5b 0 1 ac 0
vs5b s5b 0 0 ac 0
vb5b b5b 0 -0.5 ac 1
* device x6 explicit -1.2 0.5 0
m6d d6d g6d s6d b6d explicit w=1u l=1u
vd6d d6d 0 -1.2 ac 1
vg6d g6d 0 0.5 ac 0
vs6d s6d 0 0 ac 0
vb6d b6d 0 0 ac 0
m6g d6g g6g s6g b6g explicit w=1u l=1u
vd6g d6g 0 -1.2 ac 0
vg6g g6g 0 0.5 ac 1
vs6g s6g 0 0 ac 0
vb6g b6g 0 0 ac 0
m6s d6s g6s s6s b6s explicit w=1u l=1u
vd6s d6s 0 -1.2 ac 0
vg6s g6s 0 0.5 ac 0
vs6s s6s 0 0 ac 1
vb6s b6s 0 0 ac 0
m6b d6b g6b s6b b6b explicit w=1u l=1u
vd6b d6b 0 -1.2 ac 0
vg6b g6b 0 0.5 ac 0
vs6b s6b 0 0 ac 0
vb6b b6b 0 0 ac 1
* device x7 explicit 0.6 -1 0
m7d d7d g7d s7d b7d explicit w=1u l=1u
vd7d d7d 0 0.6 ac 1
vg7d g7d 0 -1 ac 0
vs7d s7d 0 0 ac 0
vb7d b7d 0 0 ac 0
m7g d7g g7g s7g b7g explicit w=1u l=1u
vd7g d7g 0 0.6 ac 0
vg7g g7g 0 -1 ac 1
vs7g s7g 0 0 ac 0
vb7g b7g 0 0 ac 0
m7s d7s g7s s7s b7s explicit w=1u l=1u
vd7s d7s 0 0.6 ac 0
vg7s g7s 0 -1 ac 0
vs7s s7s 0 0 ac 1
vb7s b7s 0 0 ac 0
m7b d7b g7b s7b b7b explicit w=1u l=1u
vd7b d7b 0 0.6 ac 0
vg7b g7b 0 -1 ac 0
vs7b s7b 0 0 ac 0
vb7b b7b 0 0 ac 1
* device x8 defaults 0 -2 0
m8d d8d g8d s8d b8d defaults w=1u l=1u
vd8d d8d 0 0 ac 1
vg8d g8d 0 -2 ac 0
vs8d s8d 0 0 ac 0
vb8d b8d 0 0 ac 0
m8g d8g g8g s8g b8g defaults w=1u l=1u
vd8g d8g 0 0 ac 0
vg8g g8g 0 -2 ac 1
vs8g s8g 0 0 ac 0
vb8g b8g 0 0 ac 0
m8s d8s g8s s8s b8s defaults w=1u l=1u
vd8s d8s 0 0 ac 0
vg8s g8s 0 -2 ac 0
vs8s s8s 0 0 ac 1
vb8s b8s 0 0 ac 0
m8b d8b g8b s8b b8b defaults w=1u l=1u
vd8b d8b 0 0 ac 0
vg8b g8b 0 -2 ac 0
vs8b s8b 0 0 ac 0
vb8b b8b 0 0 ac 1
* device x9 defaults 0 0 0
m9d d9d g9d s9d b9d defaults w=1u l=1u
vd9d d9d 0 0 ac 1
vg9d g9d 0 0 ac 0
vs9d s9d 0 0 ac 0
vb9d b9d 0 0 ac 0
m9g d9g g9g s9g b9g defaults w=1u l=1u
vd9g d9g 0 0 ac 0
vg9g g9g 0 0 ac 1
vs9g s9g 0 0 ac 0
vb9g b9g 0 0 ac 0
m9s d9s g9s s9s b9s defaults w=1u l=1u
vd9s d9s 0 0 ac 0
vg9s g9s 0 0 ac 0
vs9s s9s 0 0 ac 1
vb9s b9s 0 0 ac 0
m9b d9b g9b s9b b9b defaults w=1u l=1u
vd9b d9b 0 0 ac 0
vg9b g9b 0 0 ac 0
vs9b s9b 0 0 ac 0
vb9b b9b 0 0 ac 1
* device x10 defaults 0 1.2 0
m10d d10d g10d s10d b10d defaults w=1u l=1u
vd10d d10d 0 0 ac 1
vg10d g10d 0 1.2 ac 0
vs10d s10d 0 0 ac 0
vb10d b10d 0 0 ac 0
m10g d10g g10g s10g b10g defaults w=1u l=1u
vd10g d10g 0 0 ac 0
vg10g g10g 0 1.2 ac 1
vs10g s10g 0 0 ac 0
vb10g b10g 0 0 ac 0
m10s d10s g10s s10s b10s defaults w=1u l=1u
vd10s d10s 0 0 ac 0
vg10s g10s 0 1.2 ac 0
vs10s s10s 0 0 ac 1
vb10s b10s 0 0 ac 0
m10b d10b g10b s10b b10b defaults w=1u l=1u
vd10b d10b 0 0 ac 0
vg10b g10b 0 1.2 ac 0
vs10b s10b 0 0 ac 0
vb10b b10b 0 0 ac 1
* device x11 defaults 1.2 1.2 0
m11d d11d g11d s11d b11d defaults w=1u l=1u
vd11d d11d 0 1.2 ac 1
vg11d g11d 0 1.2 ac 0
vs11d s11d 0 0 ac 0
vb11d b11d 0 0 ac 0
m11g d11g g11g s11g b11g defaults w=1u l=1u
vd11g d11g 0 1.2 ac 0
vg11g g11g 0 1.2 ac 1
vs11g s11g 0 0 ac 0
vb11g b11g 0 0 ac 0
m11s d11s g11s s11s b11s defaults w=1u l=1u
vd11s d11s 0 1.2 ac 0
vg11s g11s 0 1.2 ac 0
vs11s s11s 0 0 ac 1
vb11s b11s 0 0 ac 0
m11b d11b g11b s11b b11b defaults w=1u l=1u
vd11b d11b 0 1.2 ac 0
vg11b g11b 0 1.2 ac 0
vs11b s11b 0 0 ac 0
vb11b b11b 0 0 ac 1
* device x12 defaults 0.05 1 -0.5
m12d d12d g12d s12d b12d defaults w=1u l=1u
vd12d d12d 0 0.05 ac 1
vg12d g12d 0 1 ac 0
vs12d s12d 0 0 ac 0
vb12d b12d 0 -0.5 ac 0
m12g d12g g12g s12g b12g defaults w=1u l=1u
vd12g d12g 0 0.05 ac 0
vg12g g12g 0 1 ac 1
vs12g s12g 0 0 ac 0
vb12g b12g 0 -0.5 ac 0
m12s d12s g12s s12s b12s defaults w=1u l=1u
vd12s d12s 0 0.05 ac 0
vg12s g12s 0 1 ac 0
vs12s s12s 0 0 ac 1
vb12s b12s 0 -0.5 ac 0
m12b d12b g12b s12b b12b defaults w=1u l=1u
vd12b d12b 0 0.05 ac 0
vg12b g12b 0 1 ac 0
vs12b s12b 0 0 ac 0
vb12b b12b 0 -0.5 ac 1
* device x13 defaults -1.2 0.5 0
m13d d13d g13d s13d b13d defaults w=1u l=1u
vd13d d13d 0 -1.2 ac 1
vg13d g13d 0 0.5 ac 0
vs13d s13d 0 0 ac 0
vb13d b13d 0 0 ac 0
m13g d13g g13g s13g b13g defaults w=1u l=1u
vd13g d13g 0 -1.2 ac 0
vg13g g13g 0 0.5 ac 1
vs13g s13g 0 0 ac 0
vb13g b13g 0 0 ac 0
m13s d13s g13s s13s b13s defaults w=1u l=1u
vd13s d13s 0 -1.2 ac 0
vg13s g13s 0 0.5 ac 0
vs13s s13s 0 0 ac 1
vb13s b13s 0 0 ac 0
m13b d13b g13b s13b b13b defaults w=1u l=1u
vd13b d13b 0 -1.2 ac 0
vg13b g13b 0 0.5 ac 0
vs13b s13b 0 0 ac 0
vb13b b13b 0 0 ac 1
* device x14 defaults 0.6 -1 0
m14d d14d g14d s14d b14d defaults w=1u l=1u
vd14d d14d 0 0.6 ac 1
vg14d g14d 0 -1 ac 0
vs14d s14d 0 0 ac 0
vb14d b14d 0 0 ac 0
m14g d14g g14g s14g b14g defaults w=1u l=1u
vd14g d14g 0 0.6 ac 0
vg14g g14g 0 -1 ac 1
vs14g s14g 0 0 ac 0
vb14g b14g 0 0 ac 0
m14s d14s g14s s14s b14s defaults w=1u l=1u
vd14s d14s 0 0.6 ac 0
vg14s g14s 0 -1 ac 0
vs14s s14s 0 0 ac 1
vb14s b14s 0 0 ac 0
m14b d14b g14b s14b b14b defaults w=1u l=1u
vd14b d14b 0 0.6 ac 0
vg14b g14b 0 -1 ac 0
vs14b s14b 0 0 ac 0
vb14b b14b 0 0 ac 1
* device x15 dlc 0 -2 0
m15d d15d g15d s15d b15d dlc w=1u l=1u
vd15d d15d 0 0 ac 1
vg15d g15d 0 -2 ac 0
vs15d s15d 0 0 ac 0
vb15d b15d 0 0 ac 0
m15g d15g g15g s15g b15g dlc w=1u l=1u
vd15g d15g 0 0 ac 0
vg15g g15g 0 -2 ac 1
vs15g s15g 0 0 ac 0
vb15g b15g 0 0 ac 0
m15s d15s g15s s15s b15s dlc w=1u l=1u
vd15s d15s 0 0 ac 0
vg15s g15s 0 -2 ac 0
vs15s s15s 0 0 ac 1
vb15s b15s 0 0 ac 0
m15b d15b g15b s15b b15b dlc w=1u l=1u
vd15b d15b 0 0 ac 0
vg15b g15b 0 -2 ac 0
vs15b s15b 0 0 ac 0
vb15b b15b 0 0 ac 1
* device x16 dlc 0 0 0
m16d d16d g16d s16d b16d dlc w=1u l=1u
vd16d d16d 0 0 ac 1
vg16d g16d 0 0 ac 0
vs16d s16d 0 0 ac 0
vb16d b16d 0 0 ac 0
m16g d16g g16g s16g b16g dlc w=1u l=1u
vd16g d16g 0 0 ac 0
vg16g g16g 0 0 ac 1
vs16g s16g 0 0 ac 0
vb16g b16g 0 0 ac 0
m16s d16s g16s s16s b16s dlc w=1u l=1u
vd16s d16s 0 0 ac 0
vg16s g16s 0 0 ac 0
vs16s s16s 0 0 ac 1
vb16s b16s 0 0 ac 0
m16b d16b g16b s16b b16b dlc w=1u l=1u
vd16b d16b 0 0 ac 0
vg16b g16b 0 0 ac 0
vs16b s16b 0 0 ac 0
vb16b b16b 0 0 ac 1
* device x17 dlc 0 1.2 0
m17d d17d g17d s17d b17d dlc w=1u l=1u
vd17d d17d 0 0 ac 1
vg17d g17d 0 1.2 ac 0
vs17d s17d 0 0 ac 0
vb17d b17d 0 0 ac 0
m17g d17g g17g s17g b17g dlc w=1u l=1u
vd17g d17g 0 0 ac 0
vg17g g17g 0 1.2 ac 1
vs17g s17g 0 0 ac 0
vb17g b17g 0 0 ac 0
m17s d17s g17s s17s b17s dlc w=1u l=1u
vd17s d17s 0 0 ac 0
vg17s g17s 0 1.2 ac 0
vs17s s17s 0 0 ac 1
vb17s b17s 0 0 ac 0
m17b d17b g17b s17b b17b dlc w=1u l=1u
vd17b d17b 0 0 ac 0
vg17b g17b 0 1.2 ac 0
vs17b s17b 0 0 ac 0
vb17b b17b 0 0 ac 1
* device x18 dlc 1.2 1.2 0
m18d d18d g18d s18d b18d dlc w=1u l=1u
vd18d d18d 0 1.2 ac 1
vg18d g18d 0 1.2 ac 0
vs18d s18d 0 0 ac 0
vb18d b18d 0 0 ac 0
m18g d18g g18g s18g b18g dlc w=1u l=1u
vd18g d18g 0 1.2 ac 0
vg18g g18g 0 1.2 ac 1
vs18g s18g 0 0 ac 0
vb18g b18g 0 0 ac 0
m18s d18s g18s s18s b18s dlc w=1u l=1u
vd18s d18s 0 1.2 ac 0
vg18s g18s 0 1.2 ac 0
vs18s s18s 0 0 ac 1
vb18s b18s 0 0 ac 0
m18b d18b g18b s18b b18b dlc w=1u l=1u
vd18b d18b 0 1.2 ac 0
vg18b g18b 0 1.2 ac 0
vs18b s18b 0 0 ac 0
vb18b b18b 0 0 ac 1
* device x19 dlc 0.05 1 -0.5
m19d d19d g19d s19d b19d dlc w=1u l=1u
vd19d d19d 0 0.05 ac 1
vg19d g19d 0 1 ac 0
vs19d s19d 0 0 ac 0
vb19d b19d 0 -0.5 ac 0
m19g d19g g19g s19g b19g dlc w=1u l=1u
vd19g d19g 0 0.05 ac 0
vg19g g19g 0 1 ac 1
vs19g s19g 0 0 ac 0
vb19g b19g 0 -0.5 ac 0
m19s d19s g19s s19s b19s dlc w=1u l=1u
vd19s d19s 0 0.05 ac 0
vg19s g19s 0 1 ac 0
vs19s s19s 0 0 ac 1
vb19s b19s 0 -0.5 ac 0
m19b d19b g19b s19b b19b dlc w=1u l=1u
vd19b d19b 0 0.05 ac 0
vg19b g19b 0 1 ac 0
vs19b s19b 0 0 ac 0
vb19b b19b 0 -0.5 ac 1
* device x20 dlc -1.2 0.5 0
m20d d20d g20d s20d b20d dlc w=1u l=1u
vd20d d20d 0 -1.2 ac 1
vg20d g20d 0 0.5 ac 0
vs20d s20d 0 0 ac 0
vb20d b20d 0 0 ac 0
m20g d20g g20g s20g b20g dlc w=1u l=1u
vd20g d20g 0 -1.2 ac 0
vg20g g20g 0 0.5 ac 1
vs20g s20g 0 0 ac 0
vb20g b20g 0 0 ac 0
m20s d20s g20s s20s b20s dlc w=1u l=1u
vd20s d20s 0 -1.2 ac 0
vg20s g20s 0 0.5 ac 0
vs20s s20s 0 0 ac 1
vb20s b20s 0 0 ac 0
m20b d20b g20b s20b b20b dlc w=1u l=1u
vd20b d20b 0 -1.2 ac 0
vg20b g20b 0 0.5 ac 0
vs20b s20b 0 0 ac 0
vb20b b20b 0 0 ac 1
* device x21 dlc 0.6 -1 0
m21d d21d g21d s21d b21d dlc w=1u l=1u
vd21d d21d 0 0.6 ac 1
vg21d g21d 0 -1 ac 0
vs21d s21d 0 0 ac 0
vb21d b21d 0 0 ac 0
m21g d21g g21g s21g b21g dlc w=1u l=1u
vd21g d21g 0 0.6 ac 0
vg21g g21g 0 -1 ac 1
vs21g s21g 0 0 ac 0
vb21g b21g 0 0 ac 0
m21s d21s g21s s21s b21s dlc w=1u l=1u
vd21s d21s 0 0.6 ac 0
vg21s g21s 0 -1 ac 0
vs21s s21s 0 0 ac 1
vb21s b21s 0 0 ac 0
m21b d21b g21b s21b b21b dlc w=1u l=1u
vd21b d21b 0 0.6 ac 0
vg21b g21b 0 -1 ac 0
vs21b s21b 0 0 ac 0
vb21b b21b 0 0 ac 1
* device x22 wint 0 -2 0
m22d d22d g22d s22d b22d wint w=1u l=1u
vd22d d22d 0 0 ac 1
vg22d g22d 0 -2 ac 0
vs22d s22d 0 0 ac 0
vb22d b22d 0 0 ac 0
m22g d22g g22g s22g b22g wint w=1u l=1u
vd22g d22g 0 0 ac 0
vg22g g22g 0 -2 ac 1
vs22g s22g 0 0 ac 0
vb22g b22g 0 0 ac 0
m22s d22s g22s s22s b22s wint w=1u l=1u
vd22s d22s 0 0 ac 0
vg22s g22s 0 -2 ac 0
vs22s s22s 0 0 ac 1
vb22s b22s 0 0 ac 0
m22b d22b g22b s22b b22b wint w=1u l=1u
vd22b d22b 0 0 ac 0
vg22b g22b 0 -2 ac 0
vs22b s22b 0 0 ac 0
vb22b b22b 0 0 ac 1
* device x23 wint 0 0 0
m23d d23d g23d s23d b23d wint w=1u l=1u
vd23d d23d 0 0 ac 1
vg23d g23d 0 0 ac 0
vs23d s23d 0 0 ac 0
vb23d b23d 0 0 ac 0
m23g d23g g23g s23g b23g wint w=1u l=1u
vd23g d23g 0 0 ac 0
vg23g g23g 0 0 ac 1
vs23g s23g 0 0 ac 0
vb23g b23g 0 0 ac 0
m23s d23s g23s s23s b23s wint w=1u l=1u
vd23s d23s 0 0 ac 0
vg23s g23s 0 0 ac 0
vs23s s23s 0 0 ac 1
vb23s b23s 0 0 ac 0
m23b d23b g23b s23b b23b wint w=1u l=1u
vd23b d23b 0 0 ac 0
vg23b g23b 0 0 ac 0
vs23b s23b 0 0 ac 0
vb23b b23b 0 0 ac 1
* device x24 wint 0 1.2 0
m24d d24d g24d s24d b24d wint w=1u l=1u
vd24d d24d 0 0 ac 1
vg24d g24d 0 1.2 ac 0
vs24d s24d 0 0 ac 0
vb24d b24d 0 0 ac 0
m24g d24g g24g s24g b24g wint w=1u l=1u
vd24g d24g 0 0 ac 0
vg24g g24g 0 1.2 ac 1
vs24g s24g 0 0 ac 0
vb24g b24g 0 0 ac 0
m24s d24s g24s s24s b24s wint w=1u l=1u
vd24s d24s 0 0 ac 0
vg24s g24s 0 1.2 ac 0
vs24s s24s 0 0 ac 1
vb24s b24s 0 0 ac 0
m24b d24b g24b s24b b24b wint w=1u l=1u
vd24b d24b 0 0 ac 0
vg24b g24b 0 1.2 ac 0
vs24b s24b 0 0 ac 0
vb24b b24b 0 0 ac 1
* device x25 wint 1.2 1.2 0
m25d d25d g25d s25d b25d wint w=1u l=1u
vd25d d25d 0 1.2 ac 1
vg25d g25d 0 1.2 ac 0
vs25d s25d 0 0 ac 0
vb25d b25d 0 0 ac 0
m25g d25g g25g s25g b25g wint w=1u l=1u
vd25g d25g 0 1.2 ac 0
vg25g g25g 0 1.2 ac 1
vs25g s25g 0 0 ac 0
vb25g b25g 0 0 ac 0
m25s d25s g25s s25s b25s wint w=1u l=1u
vd25s d25s 0 1.2 ac 0
vg25s g25s 0 1.2 ac 0
vs25s s25s 0 0 ac 1
vb25s b25s 0 0 ac 0
m25b d25b g25b s25b b25b wint w=1u l=1u
vd25b d25b 0 1.2 ac 0
vg25b g25b 0 1.2 ac 0
vs25b s25b 0 0 ac 0
vb25b b25b 0 0 ac 1
* device x26 wint 0.05 1 -0.5
m26d d26d g26d s26d b26d wint w=1u l=1u
vd26d d26d 0 0.05 ac 1
vg26d g26d 0 1 ac 0
vs26d s26d 0 0 ac 0
vb26d b26d 0 -0.5 ac 0
m26g d26g g26g s26g b26g wint w=1u l=1u
vd26g d26g 0 0.05 ac 0
vg26g g26g 0 1 ac 1
vs26g s26g 0 0 ac 0
vb26g b26g 0 -0.5 ac 0
m26s d26s g26s s26s b26s wint w=1u l=1u
vd26s d26s 0 0.05 ac 0
vg26s g26s 0 1 ac 0
vs26s s26s 0 0 ac 1
vb26s b26s 0 -0.5 ac 0
m26b d26b g26b s26b b26b wint w=1u l=1u
vd26b d26b 0 0.05 ac 0
vg26b g26b 0 1 ac 0
vs26b s26b 0 0 ac 0
vb26b b26b 0 -0.5 ac 1
* device x27 wint -1.2 0.5 0
m27d d27d g27d s27d b27d wint w=1u l=1u
vd27d d27d 0 -1.2 ac 1
vg27d g27d 0 0.5 ac 0
vs27d s27d 0 0 ac 0
vb27d b27d 0 0 ac 0
m27g d27g g27g s27g b27g wint w=1u l=1u
vd27g d27g 0 -1.2 ac 0
vg27g g27g 0 0.5 ac 1
vs27g s27g 0 0 ac 0
vb27g b27g 0 0 ac 0
m27s d27s g27s s27s b27s wint w=1u l=1u
vd27s d27s 0 -1.2 ac 0
vg27s g27s 0 0.5 ac 0
vs27s s27s 0 0 ac 1
vb27s b27s 0 0 ac 0
m27b d27b g27b s27b b27b wint w=1u l=1u
vd27b d27b 0 -1.2 ac 0
vg27b g27b 0 0.5 ac 0
vs27b s27b 0 0 ac 0
vb27b b27b 0 0 ac 1
* device x28 wint 0.6 -1 0
m28d d28d g28d s28d b28d wint w=1u l=1u
vd28d d28d 0 0.6 ac 1
vg28d g28d 0 -1 ac 0
vs28d s28d 0 0 ac 0
vb28d b28d 0 0 ac 0
m28g d28g g28g s28g b28g wint w=1u l=1u
vd28g d28g 0 0.6 ac 0
vg28g g28g 0 -1 ac 1
vs28g s28g 0 0 ac 0
vb28g b28g 0 0 ac 0
m28s d28s g28s s28s b28s wint w=1u l=1u
vd28s d28s 0 0.6 ac 0
vg28s g28s 0 -1 ac 0
vs28s s28s 0 0 ac 1
vb28s b28s 0 0 ac 0
m28b d28b g28b s28b b28b wint w=1u l=1u
vd28b d28b 0 0.6 ac 0
vg28b g28b 0 -1 ac 0
vs28b s28b 0 0 ac 0
vb28b b28b 0 0 ac 1
* device x29 kappa 0 -2 0
m29d d29d g29d s29d b29d kappa w=1u l=1u
vd29d d29d 0 0 ac 1
vg29d g29d 0 -2 ac 0
vs29d s29d 0 0 ac 0
vb29d b29d 0 0 ac 0
m29g d29g g29g s29g b29g kappa w=1u l=1u
vd29g d29g 0 0 ac 0
vg29g g29g 0 -2 ac 1
vs29g s29g 0 0 ac 0
vb29g b29g 0 0 ac 0
m29s d29s g29s s29s b29s kappa w=1u l=1u
vd29s d29s 0 0 ac 0
vg29s g29s 0 -2 ac 0
vs29s s29s 0 0 ac 1
vb29s b29s 0 0 ac 0
m29b d29b g29b s29b b29b kappa w=1u l=1u
vd29b d29b 0 0 ac 0
vg29b g29b 0 -2 ac 0
vs29b s29b 0 0 ac 0
vb29b b29b 0 0 ac 1
* device x30 kappa 0 0 0
m30d d30d g30d s30d b30d kappa w=1u l=1u
vd30d d30d 0 0 ac 1
vg30d g30d 0 0 ac 0
vs30d s30d 0 0 ac 0
vb30d b30d 0 0 ac 0
m30g d30g g30g s30g b30g kappa w=1u l=1u
vd30g d30g 0 0 ac 0
vg30g g30g 0 0 ac 1
vs30g s30g 0 0 ac 0
vb30g b30g 0 0 ac 0
m30s d30s g30s s30s b30s kappa w=1u l=1u
vd30s d30s 0 0 ac 0
vg30s g30s 0 0 ac 0
vs30s s30s 0 0 ac 1
vb30s b30s 0 0 ac 0
m30b d30b g30b s30b b30b kappa w=1u l=1u
vd30b d30b 0 0 ac 0
vg30b g30b 0 0 ac 0
vs30b s30b 0 0 ac 0
vb30b b30b 0 0 ac 1
* device x31 kappa 0 1.2 0
m31d d31d g31d s31d b31d kappa w=1u l=1u
vd31d d31d 0 0 ac 1
vg31d g31d 0 1.2 ac 0
vs31d s31d 0 0 ac 0
vb31d b31d 0 0 ac 0
m31g d31g g31g s31g b31g kappa w=1u l=1u
vd31g d31g 0 0 ac 0
vg31g g31g 0 1.2 ac 1
vs31g s31g 0 0 ac 0
vb31g b31g 0 0 ac 0
m31s d31s g31s s31s b31s kappa w=1u l=1u
vd31s d31s 0 0 ac 0
vg31s g31s 0 1.2 ac 0
vs31s s31s 0 0 ac 1
vb31s b31s 0 0 ac 0
m31b d31b g31b s31b b31b kappa w=1u l=1u
vd31b d31b 0 0 ac 0
vg31b g31b 0 1.2 ac 0
vs31b s31b 0 0 ac 0
vb31b b31b 0 0 ac 1
* device x32 kappa 1.2 1.2 0
m32d d32d g32d s32d b32d kappa w=1u l=1u
vd32d d32d 0 1.2 ac 1
vg32d g32d 0 1.2 ac 0
vs32d s32d 0 0 ac 0
vb32d b32d 0 0 ac 0
m32g d32g g32g s32g b32g kappa w=1u l=1u
vd32g d32g 0 1.2 ac 0
vg32g g32g 0 1.2 ac 1
vs32g s32g 0 0 ac 0
vb32g b32g 0 0 ac 0
m32s d32s g32s s32s b32s kappa w=1u l=1u
vd32s d32s 0 1.2 ac 0
vg32s g32s 0 1.2 ac 0
vs32s s32s 0 0 ac 1
vb32s b32s 0 0 ac 0
m32b d32b g32b s32b b32b kappa w=1u l=1u
vd32b d32b 0 1.2 ac 0
vg32b g32b 0 1.2 ac 0
vs32b s32b 0 0 ac 0
vb32b b32b 0 0 ac 1
* device x33 kappa 0.05 1 -0.5
m33d d33d g33d s33d b33d kappa w=1u l=1u
vd33d d33d 0 0.05 ac 1
vg33d g33d 0 1 ac 0
vs33d s33d 0 0 ac 0
vb33d b33d 0 -0.5 ac 0
m33g d33g g33g s33g b33g kappa w=1u l=1u
vd33g d33g 0 0.05 ac 0
vg33g g33g 0 1 ac 1
vs33g s33g 0 0 ac 0
vb33g b33g 0 -0.5 ac 0
m33s d33s g33s s33s b33s kappa w=1u l=1u
vd33s d33s 0 0.05 ac 0
vg33s g33s 0 1 ac 0
vs33s s33s 0 0 ac 1
vb33s b33s 0 -0.5 ac 0
m33b d33b g33b s33b b33b kappa w=1u l=1u
vd33b d33b 0 0.05 ac 0
vg33b g33b 0 1 ac 0
vs33b s33b 0 0 ac 0
vb33b b33b 0 -0.5 ac 1
* device x34 kappa -1.2 0.5 0
m34d d34d g34d s34d b34d kappa w=1u l=1u
vd34d d34d 0 -1.2 ac 1
vg34d g34d 0 0.5 ac 0
vs34d s34d 0 0 ac 0
vb34d b34d 0 0 ac 0
m34g d34g g34g s34g b34g kappa w=1u l=1u
vd34g d34g 0 -1.2 ac 0
vg34g g34g 0 0.5 ac 1
vs34g s34g 0 0 ac 0
vb34g b34g 0 0 ac 0
m34s d34s g34s s34s b34s kappa w=1u l=1u
vd34s d34s 0 -1.2 ac 0
vg34s g34s 0 0.5 ac 0
vs34s s34s 0 0 ac 1
vb34s b34s 0 0 ac 0
m34b d34b g34b s34b b34b kappa w=1u l=1u
vd34b d34b 0 -1.2 ac 0
vg34b g34b 0 0.5 ac 0
vs34b s34b 0 0 ac 0
vb34b b34b 0 0 ac 1
* device x35 kappa 0.6 -1 0
m35d d35d g35d s35d b35d kappa w=1u l=1u
vd35d d35d 0 0.6 ac 1
vg35d g35d 0 -1 ac 0
vs35d s35d 0 0 ac 0
vb35d b35d 0 0 ac 0
m35g d35g g35g s35g b35g kappa w=1u l=1u
vd35g d35g 0 0.6 ac 0
vg35g g35g 0 -1 ac 1
vs35g s35g 0 0 ac 0
vb35g b35g 0 0 ac 0
m35s d35s g35s s35s b35s kappa w=1u l=1u
vd35s d35s 0 0.6 ac 0
vg35s g35s 0 -1 ac 0
vs35s s35s 0 0 ac 1
vb35s b35s 0 0 ac 0
m35b d35b g35b s35b b35b kappa w=1u l=1u
vd35b d35b 0 0.6 ac 0
vg35b g35b 0 -1 ac 0
vs35b s35b 0 0 ac 0
vb35b b35b 0 0 ac 1
* device x36 negcomputed 0 -2 0
m36d d36d g36d s36d b36d negcomputed w=1u l=1u
vd36d d36d 0 0 ac 1
vg36d g36d 0 -2 ac 0
vs36d s36d 0 0 ac 0
vb36d b36d 0 0 ac 0
m36g d36g g36g s36g b36g negcomputed w=1u l=1u
vd36g d36g 0 0 ac 0
vg36g g36g 0 -2 ac 1
vs36g s36g 0 0 ac 0
vb36g b36g 0 0 ac 0
m36s d36s g36s s36s b36s negcomputed w=1u l=1u
vd36s d36s 0 0 ac 0
vg36s g36s 0 -2 ac 0
vs36s s36s 0 0 ac 1
vb36s b36s 0 0 ac 0
m36b d36b g36b s36b b36b negcomputed w=1u l=1u
vd36b d36b 0 0 ac 0
vg36b g36b 0 -2 ac 0
vs36b s36b 0 0 ac 0
vb36b b36b 0 0 ac 1
* device x37 negcomputed 0 0 0
m37d d37d g37d s37d b37d negcomputed w=1u l=1u
vd37d d37d 0 0 ac 1
vg37d g37d 0 0 ac 0
vs37d s37d 0 0 ac 0
vb37d b37d 0 0 ac 0
m37g d37g g37g s37g b37g negcomputed w=1u l=1u
vd37g d37g 0 0 ac 0
vg37g g37g 0 0 ac 1
vs37g s37g 0 0 ac 0
vb37g b37g 0 0 ac 0
m37s d37s g37s s37s b37s negcomputed w=1u l=1u
vd37s d37s 0 0 ac 0
vg37s g37s 0 0 ac 0
vs37s s37s 0 0 ac 1
vb37s b37s 0 0 ac 0
m37b d37b g37b s37b b37b negcomputed w=1u l=1u
vd37b d37b 0 0 ac 0
vg37b g37b 0 0 ac 0
vs37b s37b 0 0 ac 0
vb37b b37b 0 0 ac 1
* device x38 negcomputed 0 1.2 0
m38d d38d g38d s38d b38d negcomputed w=1u l=1u
vd38d d38d 0 0 ac 1
vg38d g38d 0 1.2 ac 0
vs38d s38d 0 0 ac 0
vb38d b38d 0 0 ac 0
m38g d38g g38g s38g b38g negcomputed w=1u l=1u
vd38g d38g 0 0 ac 0
vg38g g38g 0 1.2 ac 1
vs38g s38g 0 0 ac 0
vb38g b38g 0 0 ac 0
m38s d38s g38s s38s b38s negcomputed w=1u l=1u
vd38s d38s 0 0 ac 0
vg38s g38s 0 1.2 ac 0
vs38s s38s 0 0 ac 1
vb38s b38s 0 0 ac 0
m38b d38b g38b s38b b38b negcomputed w=1u l=1u
vd38b d38b 0 0 ac 0
vg38b g38b 0 1.2 ac 0
vs38b s38b 0 0 ac 0
vb38b b38b 0 0 ac 1
* device x39 negcomputed 1.2 1.2 0
m39d d39d g39d s39d b39d negcomputed w=1u l=1u
vd39d d39d 0 1.2 ac 1
vg39d g39d 0 1.2 ac 0
vs39d s39d 0 0 ac 0
vb39d b39d 0 0 ac 0
m39g d39g g39g s39g b39g negcomputed w=1u l=1u
vd39g d39g 0 1.2 ac 0
vg39g g39g 0 1.2 ac 1
vs39g s39g 0 0 ac 0
vb39g b39g 0 0 ac 0
m39s d39s g39s s39s b39s negcomputed w=1u l=1u
vd39s d39s 0 1.2 ac 0
vg39s g39s 0 1.2 ac 0
vs39s s39s 0 0 ac 1
vb39s b39s 0 0 ac 0
m39b d39b g39b s39b b39b negcomputed w=1u l=1u
vd39b d39b 0 1.2 ac 0
vg39b g39b 0 1.2 ac 0
vs39b s39b 0 0 ac 0
vb39b b39b 0 0 ac 1
* device x40 negcomputed 0.05 1 -0.5
m40d d40d g40d s40d b40d negcomputed w=1u l=1u
vd40d d40d 0 0.05 ac 1
vg40d g40d 0 1 ac 0
vs40d s40d 0 0 ac 0
vb40d b40d 0 -0.5 ac 0
m40g d40g g40g s40g b40g negcomputed w=1u l=1u
vd40g d40g 0 0.05 ac 0
vg40g g40g 0 1 ac 1
vs40g s40g 0 0 ac 0
vb40g b40g 0 -0.5 ac 0
m40s d40s g40s s40s b40s negcomputed w=1u l=1u
vd40s d40s 0 0.05 ac 0
vg40s g40s 0 1 ac 0
vs40s s40s 0 0 ac 1
vb40s b40s 0 -0.5 ac 0
m40b d40b g40b s40b b40b negcomputed w=1u l=1u
vd40b d40b 0 0.05 ac 0
vg40b g40b 0 1 ac 0
vs40b s40b 0 0 ac 0
vb40b b40b 0 -0.5 ac 1
* device x41 negcomputed -1.2 0.5 0
m41d d41d g41d s41d b41d negcomputed w=1u l=1u
vd41d d41d 0 -1.2 ac 1
vg41d g41d 0 0.5 ac 0
vs41d s41d 0 0 ac 0
vb41d b41d 0 0 ac 0
m41g d41g g41g s41g b41g negcomputed w=1u l=1u
vd41g d41g 0 -1.2 ac 0
vg41g g41g 0 0.5 ac 1
vs41g s41g 0 0 ac 0
vb41g b41g 0 0 ac 0
m41s d41s g41s s41s b41s negcomputed w=1u l=1u
vd41s d41s 0 -1.2 ac 0
vg41s g41s 0 0.5 ac 0
vs41s s41s 0 0 ac 1
vb41s b41s 0 0 ac 0
m41b d41b g41b s41b b41b negcomputed w=1u l=1u
vd41b d41b 0 -1.2 ac 0
vg41b g41b 0 0.5 ac 0
vs41b s41b 0 0 ac 0
vb41b b41b 0 0 ac 1
* device x42 negcomputed 0.6 -1 0
m42d d42d g42d s42d b42d negcomputed w=1u l=1u
vd42d d42d 0 0.6 ac 1
vg42d g42d 0 -1 ac 0
vs42d s42d 0 0 ac 0
vb42d b42d 0 0 ac 0
m42g d42g g42g s42g b42g negcomputed w=1u l=1u
vd42g d42g 0 0.6 ac 0
vg42g g42g 0 -1 ac 1
vs42g s42g 0 0 ac 0
vb42g b42g 0 0 ac 0
m42s d42s g42s s42s b42s negcomputed w=1u l=1u
vd42s d42s 0 0.6 ac 0
vg42s g42s 0 -1 ac 0
vs42s s42s 0 0 ac 1
vb42s b42s 0 0 ac 0
m42b d42b g42b s42b b42b negcomputed w=1u l=1u
vd42b d42b 0 0.6 ac 0
vg42b g42b 0 -1 ac 0
vs42b s42b 0 0 ac 0
vb42b b42b 0 0 ac 1
* device x43 negwritten 0 -2 0
m43d d43d g43d s43d b43d negwritten w=1u l=1u
vd43d d43d 0 0 ac 1
vg43d g43d 0 -2 ac 0
vs43d s43d 0 0 ac 0
vb43d b43d 0 0 ac 0
m43g d43g g43g s43g b43g negwritten w=1u l=1u
vd43g d43g 0 0 ac 0
vg43g g43g 0 -2 ac 1
vs43g s43g 0 0 ac 0
vb43g b43g 0 0 ac 0
m43s d43s g43s s43s b43s negwritten w=1u l=1u
vd43s d43s 0 0 ac 0
vg43s g43s 0 -2 ac 0
vs43s s43s 0 0 ac 1
vb43s b43s 0 0 ac 0
m43b d43b g43b s43b b43b negwritten w=1u l=1u
vd43b d43b 0 0 ac 0
vg43b g43b 0 -2 ac 0
vs43b s43b 0 0 ac 0
vb43b b43b 0 0 ac 1
* device x44 negwritten 0 0 0
m44d d44d g44d s44d b44d negwritten w=1u l=1u
vd44d d44d 0 0 ac 1
vg44d g44d 0 0 ac 0
vs44d s44d 0 0 ac 0
vb44d b44d 0 0 ac 0
m44g d44g g44g s44g b44g negwritten w=1u l=1u
vd44g d44g 0 0 ac 0
vg44g g44g 0 0 ac 1
vs44g s44g 0 0 ac 0
vb44g b44g 0 0 ac 0
m44s d44s g44s s44s b44s negwritten w=1u l=1u
vd44s d44s 0 0 ac 0
vg44s g44s 0 0 ac 0
vs44s s44s 0 0 ac 1
vb44s b44s 0 0 ac 0
m44b d44b g44b s44b b44b negwritten w=1u l=1u
vd44b d44b 0 0 ac 0
vg44b g44b 0 0 ac 0
vs44b s44b 0 0 ac 0
vb44b b44b 0 0 ac 1
* device x45 negwritten 0 1.2 0
m45d d45d g45d s45d b45d negwritten w=1u l=1u
vd45d d45d 0 0 ac 1
vg45d g45d 0 1.2 ac 0
vs45d s45d 0 0 ac 0
vb45d b45d 0 0 ac 0
m45g d45g g45g s45g b45g negwritten w=1u l=1u
vd45g d45g 0 0 ac 0
vg45g g45g 0 1.2 ac 1
vs45g s45g 0 0 ac 0
vb45g b45g 0 0 ac 0
m45s d45s g45s s45s b45s negwritten w=1u l=1u
vd45s d45s 0 0 ac 0
vg45s g45s 0 1.2 ac 0
vs45s s45s 0 0 ac 1
vb45s b45s 0 0 ac 0
m45b d45b g45b s45b b45b negwritten w=1u l=1u
vd45b d45b 0 0 ac 0
vg45b g45b 0 1.2 ac 0
vs45b s45b 0 0 ac 0
vb45b b45b 0 0 ac 1
* device x46 negwritten 1.2 1.2 0
m46d d46d g46d s46d b46d negwritten w=1u l=1u
vd46d d46d 0 1.2 ac 1
vg46d g46d 0 1.2 ac 0
vs46d s46d 0 0 ac 0
vb46d b46d 0 0 ac 0
m46g d46g g46g s46g b46g negwritten w=1u l=1u
vd46g d46g 0 1.2 ac 0
vg46g g46g 0 1.2 ac 1
vs46g s46g 0 0 ac 0
vb46g b46g 0 0 ac 0
m46s d46s g46s s46s b46s negwritten w=1u l=1u
vd46s d46s 0 1.2 ac 0
vg46s g46s 0 1.2 ac 0
vs46s s46s 0 0 ac 1
vb46s b46s 0 0 ac 0
m46b d46b g46b s46b b46b negwritten w=1u l=1u
vd46b d46b 0 1.2 ac 0
vg46b g46b 0 1.2 ac 0
vs46b s46b 0 0 ac 0
vb46b b46b 0 0 ac 1
* device x47 negwritten 0.05 1 -0.5
m47d d47d g47d s47d b47d negwritten w=1u l=1u
vd47d d47d 0 0.05 ac 1
vg47d g47d 0 1 ac 0
vs47d s47d 0 0 ac 0
vb47d b47d 0 -0.5 ac 0
m47g d47g g47g s47g b47g negwritten w=1u l=1u
vd47g d47g 0 0.05 ac 0
vg47g g47g 0 1 ac 1
vs47g s47g 0 0 ac 0
vb47g b47g 0 -0.5 ac 0
m47s d47s g47s s47s b47s negwritten w=1u l=1u
vd47s d47s 0 0.05 ac 0
vg47s g47s 0 1 ac 0
vs47s s47s 0 0 ac 1
vb47s b47s 0 -0.5 ac 0
m47b d47b g47b s47b b47b negwritten w=1u l=1u
vd47b d47b 0 0.05 ac 0
vg47b g47b 0 1 ac 0
vs47b s47b 0 0 ac 0
vb47b b47b 0 -0.5 ac 1
* device x48 negwritten -1.2 0.5 0
m48d d48d g48d s48d b48d negwritten w=1u l=1u
vd48d d48d 0 -1.2 ac 1
vg48d g48d 0 0.5 ac 0
vs48d s48d 0 0 ac 0
vb48d b48d 0 0 ac 0
m48g d48g g48g s48g b48g negwritten w=1u l=1u
vd48g d48g 0 -1.2 ac 0
vg48g g48g 0 0.5 ac 1
vs48g s48g 0 0 ac 0
vb48g b48g 0 0 ac 0
m48s d48s g48s s48s b48s negwritten w=1u l=1u
vd48s d48s 0 -1.2 ac 0
vg48s g48s 0 0.5 ac 0
vs48s s48s 0 0 ac 1
vb48s b48s 0 0 ac 0
m48b d48b g48b s48b b48b negwritten w=1u l=1u
vd48b d48b 0 -1.2 ac 0
vg48b g48b 0 0.5 ac 0
vs48b s48b 0 0 ac 0
vb48b b48b 0 0 ac 1
* device x49 negwritten 0.6 -1 0
m49d d49d g49d s49d b49d negwritten w=1u l=1u
vd49d d49d 0 0.6 ac 1
vg49d g49d 0 -1 ac 0
vs49d s49d 0 0 ac 0
vb49d b49d 0 0 ac 0
m49g d49g g49g s49g b49g negwritten w=1u l=1u
vd49g d49g 0 0.6 ac 0
vg49g g49g 0 -1 ac 1
vs49g s49g 0 0 ac 0
vb49g b49g 0 0 ac 0
m49s d49s g49s s49s b49s negwritten w=1u l=1u
vd49s d49s 0 0.6 ac 0
vg49s g49s 0 -1 ac 0
vs49s s49s 0 0 ac 1
vb49s b49s 0 0 ac 0
m49b d49b g49b s49b b49b negwritten w=1u l=1u
vd49b d49b 0 0.6 ac 0
vg49b g49b 0 -1 ac 0
vs49b s49b 0 0 ac 0
vb49b b49b 0 0 ac 1
* device x50 lbase 0 -2 0
m50d d50d g50d s50d b50d lbase w=1u l=1u
vd50d d50d 0 0 ac 1
vg50d g50d 0 -2 ac 0
vs50d s50d 0 0 ac 0
vb50d b50d 0 0 ac 0
m50g d50g g50g s50g b50g lbase w=1u l=1u
vd50g d50g 0 0 ac 0
vg50g g50g 0 -2 ac 1
vs50g s50g 0 0 ac 0
vb50g b50g 0 0 ac 0
m50s d50s g50s s50s b50s lbase w=1u l=1u
vd50s d50s 0 0 ac 0
vg50s g50s 0 -2 ac 0
vs50s s50s 0 0 ac 1
vb50s b50s 0 0 ac 0
m50b d50b g50b s50b b50b lbase w=1u l=1u
vd50b d50b 0 0 ac 0
vg50b g50b 0 -2 ac 0
vs50b s50b 0 0 ac 0
vb50b b50b 0 0 ac 1
* device x51 lbase 0 0 0
m51d d51d g51d s51d b51d lbase w=1u l=1u
vd51d d51d 0 0 ac 1
vg51d g51d 0 0 ac 0
vs51d s51d 0 0 ac 0
vb51d b51d 0 0 ac 0
m51g d51g g51g s51g b51g lbase w=1u l=1u
vd51g d51g 0 0 ac 0
vg51g g51g 0 0 ac 1
vs51g s51g 0 0 ac 0
vb51g b51g 0 0 ac 0
m51s d51s g51s s51s b51s lbase w=1u l=1u
vd51s d51s 0 0 ac 0
vg51s g51s 0 0 ac 0
vs51s s51s 0 0 ac 1
vb51s b51s 0 0 ac 0
m51b d51b g51b s51b b51b lbase w=1u l=1u
vd51b d51b 0 0 ac 0
vg51b g51b 0 0 ac 0
vs51b s51b 0 0 ac 0
vb51b b51b 0 0 ac 1
* device x52 lbase 0 1.2 0
m52d d52d g52d s52d b52d lbase w=1u l=1u
vd52d d52d 0 0 ac 1
vg52d g52d 0 1.2 ac 0
vs52d s52d 0 0 ac 0
vb52d b52d 0 0 ac 0
m52g d52g g52g s52g b52g lbase w=1u l=1u
vd52g d52g 0 0 ac 0
vg52g g52g 0 1.2 ac 1
vs52g s52g 0 0 ac 0
vb52g b52g 0 0 ac 0
m52s d52s g52s s52s b52s lbase w=1u l=1u
vd52s d52s 0 0 ac 0
vg52s g52s 0 1.2 ac 0
vs52s s52s 0 0 ac 1
vb52s b52s 0 0 ac 0
m52b d52b g52b s52b b52b lbase w=1u l=1u
vd52b d52b 0 0 ac 0
vg52b g52b 0 1.2 ac 0
vs52b s52b 0 0 ac 0
vb52b b52b 0 0 ac 1
* device x53 lbase 1.2 1.2 0
m53d d53d g53d s53d b53d lbase w=1u l=1u
vd53d d53d 0 1.2 ac 1
vg53d g53d 0 1.2 ac 0
vs53d s53d 0 0 ac 0
vb53d b53d 0 0 ac 0
m53g d53g g53g s53g b53g lbase w=1u l=1u
vd53g d53g 0 1.2 ac 0
vg53g g53g 0 1.2 ac 1
vs53g s53g 0 0 ac 0
vb53g b53g 0 0 ac 0
m53s d53s g53s s53s b53s lbase w=1u l=1u
vd53s d53s 0 1.2 ac 0
vg53s g53s 0 1.2 ac 0
vs53s s53s 0 0 ac 1
vb53s b53s 0 0 ac 0
m53b d53b g53b s53b b53b lbase w=1u l=1u
vd53b d53b 0 1.2 ac 0
vg53b g53b 0 1.2 ac 0
vs53b s53b 0 0 ac 0
vb53b b53b 0 0 ac 1
* device x54 lbase 0.05 1 -0.5
m54d d54d g54d s54d b54d lbase w=1u l=1u
vd54d d54d 0 0.05 ac 1
vg54d g54d 0 1 ac 0
vs54d s54d 0 0 ac 0
vb54d b54d 0 -0.5 ac 0
m54g d54g g54g s54g b54g lbase w=1u l=1u
vd54g d54g 0 0.05 ac 0
vg54g g54g 0 1 ac 1
vs54g s54g 0 0 ac 0
vb54g b54g 0 -0.5 ac 0
m54s d54s g54s s54s b54s lbase w=1u l=1u
vd54s d54s 0 0.05 ac 0
vg54s g54s 0 1 ac 0
vs54s s54s 0 0 ac 1
vb54s b54s 0 -0.5 ac 0
m54b d54b g54b s54b b54b lbase w=1u l=1u
vd54b d54b 0 0.05 ac 0
vg54b g54b 0 1 ac 0
vs54b s54b 0 0 ac 0
vb54b b54b 0 -0.5 ac 1
* device x55 lbase -1.2 0.5 0
m55d d55d g55d s55d b55d lbase w=1u l=1u
vd55d d55d 0 -1.2 ac 1
vg55d g55d 0 0.5 ac 0
vs55d s55d 0 0 ac 0
vb55d b55d 0 0 ac 0
m55g d55g g55g s55g b55g lbase w=1u l=1u
vd55g d55g 0 -1.2 ac 0
vg55g g55g 0 0.5 ac 1
vs55g s55g 0 0 ac 0
vb55g b55g 0 0 ac 0
m55s d55s g55s s55s b55s lbase w=1u l=1u
vd55s d55s 0 -1.2 ac 0
vg55s g55s 0 0.5 ac 0
vs55s s55s 0 0 ac 1
vb55s b55s 0 0 ac 0
m55b d55b g55b s55b b55b lbase w=1u l=1u
vd55b d55b 0 -1.2 ac 0
vg55b g55b 0 0.5 ac 0
vs55b s55b 0 0 ac 0
vb55b b55b 0 0 ac 1
* device x56 lbase 0.6 -1 0
m56d d56d g56d s56d b56d lbase w=1u l=1u
vd56d d56d 0 0.6 ac 1
vg56d g56d 0 -1 ac 0
vs56d s56d 0 0 ac 0
vb56d b56d 0 0 ac 0
m56g d56g g56g s56g b56g lbase w=1u l=1u
vd56g d56g 0 0.6 ac 0
vg56g g56g 0 -1 ac 1
vs56g s56g 0 0 ac 0
vb56g b56g 0 0 ac 0
m56s d56s g56s s56s b56s lbase w=1u l=1u
vd56s d56s 0 0.6 ac 0
vg56s g56s 0 -1 ac 0
vs56s s56s 0 0 ac 1
vb56s b56s 0 0 ac 0
m56b d56b g56b s56b b56b lbase w=1u l=1u
vd56b d56b 0 0.6 ac 0
vg56b g56b 0 -1 ac 0
vs56b s56b 0 0 ac 0
vb56b b56b 0 0 ac 1
* device x57 lxj 0 -2 0
m57d d57d g57d s57d b57d lxj w=1u l=1u
vd57d d57d 0 0 ac 1
vg57d g57d 0 -2 ac 0
vs57d s57d 0 0 ac 0
vb57d b57d 0 0 ac 0
m57g d57g g57g s57g b57g lxj w=1u l=1u
vd57g d57g 0 0 ac 0
vg57g g57g 0 -2 ac 1
vs57g s57g 0 0 ac 0
vb57g b57g 0 0 ac 0
m57s d57s g57s s57s b57s lxj w=1u l=1u
vd57s d57s 0 0 ac 0
vg57s g57s 0 -2 ac 0
vs57s s57s 0 0 ac 1
vb57s b57s 0 0 ac 0
m57b d57b g57b s57b b57b lxj w=1u l=1u
vd57b d57b 0 0 ac 0
vg57b g57b 0 -2 ac 0
vs57b s57b 0 0 ac 0
vb57b b57b 0 0 ac 1
* device x58 lxj 0 0 0
m58d d58d g58d s58d b58d lxj w=1u l=1u
vd58d d58d 0 0 ac 1
vg58d g58d 0 0 ac 0
vs58d s58d 0 0 ac 0
vb58d b58d 0 0 ac 0
m58g d58g g58g s58g b58g lxj w=1u l=1u
vd58g d58g 0 0 ac 0
vg58g g58g 0 0 ac 1
vs58g s58g 0 0 ac 0
vb58g b58g 0 0 ac 0
m58s d58s g58s s58s b58s lxj w=1u l=1u
vd58s d58s 0 0 ac 0
vg58s g58s 0 0 ac 0
vs58s s58s 0 0 ac 1
vb58s b58s 0 0 ac 0
m58b d58b g58b s58b b58b lxj w=1u l=1u
vd58b d58b 0 0 ac 0
vg58b g58b 0 0 ac 0
vs58b s58b 0 0 ac 0
vb58b b58b 0 0 ac 1
* device x59 lxj 0 1.2 0
m59d d59d g59d s59d b59d lxj w=1u l=1u
vd59d d59d 0 0 ac 1
vg59d g59d 0 1.2 ac 0
vs59d s59d 0 0 ac 0
vb59d b59d 0 0 ac 0
m59g d59g g59g s59g b59g lxj w=1u l=1u
vd59g d59g 0 0 ac 0
vg59g g59g 0 1.2 ac 1
vs59g s59g 0 0 ac 0
vb59g b59g 0 0 ac 0
m59s d59s g59s s59s b59s lxj w=1u l=1u
vd59s d59s 0 0 ac 0
vg59s g59s 0 1.2 ac 0
vs59s s59s 0 0 ac 1
vb59s b59s 0 0 ac 0
m59b d59b g59b s59b b59b lxj w=1u l=1u
vd59b d59b 0 0 ac 0
vg59b g59b 0 1.2 ac 0
vs59b s59b 0 0 ac 0
vb59b b59b 0 0 ac 1
* device x60 lxj 1.2 1.2 0
m60d d60d g60d s60d b60d lxj w=1u l=1u
vd60d d60d 0 1.2 ac 1
vg60d g60d 0 1.2 ac 0
vs60d s60d 0 0 ac 0
vb60d b60d 0 0 ac 0
m60g d60g g60g s60g b60g lxj w=1u l=1u
vd60g d60g 0 1.2 ac 0
vg60g g60g 0 1.2 ac 1
vs60g s60g 0 0 ac 0
vb60g b60g 0 0 ac 0
m60s d60s g60s s60s b60s lxj w=1u l=1u
vd60s d60s 0 1.2 ac 0
vg60s g60s 0 1.2 ac 0
vs60s s60s 0 0 ac 1
vb60s b60s 0 0 ac 0
m60b d60b g60b s60b b60b lxj w=1u l=1u
vd60b d60b 0 1.2 ac 0
vg60b g60b 0 1.2 ac 0
vs60b s60b 0 0 ac 0
vb60b b60b 0 0 ac 1
* device x61 lxj 0.05 1 -0.5
m61d d61d g61d s61d b61d lxj w=1u l=1u
vd61d d61d 0 0.05 ac 1
vg61d g61d 0 1 ac 0
vs61d s61d 0 0 ac 0
vb61d b61d 0 -0.5 ac 0
m61g d61g g61g s61g b61g lxj w=1u l=1u
vd61g d61g 0 0.05 ac 0
vg61g g61g 0 1 ac 1
vs61g s61g 0 0 ac 0
vb61g b61g 0 -0.5 ac 0
m61s d61s g61s s61s b61s lxj w=1u l=1u
vd61s d61s 0 0.05 ac 0
vg61s g61s 0 1 ac 0
vs61s s61s 0 0 ac 1
vb61s b61s 0 -0.5 ac 0
m61b d61b g61b s61b b61b lxj w=1u l=1u
vd61b d61b 0 0.05 ac 0
vg61b g61b 0 1 ac 0
vs61b s61b 0 0 ac 0
vb61b b61b 0 -0.5 ac 1
* device x62 lxj -1.2 0.5 0
m62d d62d g62d s62d b62d lxj w=1u l=1u
vd62d d62d 0 -1.2 ac 1
vg62d g62d 0 0.5 ac 0
vs62d s62d 0 0 ac 0
vb62d b62d 0 0 ac 0
m62g d62g g62g s62g b62g lxj w=1u l=1u
vd62g d62g 0 -1.2 ac 0
vg62g g62g 0 0.5 ac 1
vs62g s62g 0 0 ac 0
vb62g b62g 0 0 ac 0
m62s d62s g62s s62s b62s lxj w=1u l=1u
vd62s d62s 0 -1.2 ac 0
vg62s g62s 0 0.5 ac 0
vs62s s62s 0 0 ac 1
vb62s b62s 0 0 ac 0
m62b d62b g62b s62b b62b lxj w=1u l=1u
vd62b d62b 0 -1.2 ac 0
vg62b g62b 0 0.5 ac 0
vs62b s62b 0 0 ac 0
vb62b b62b 0 0 ac 1
* device x63 lxj 0.6 -1 0
m63d d63d g63d s63d b63d lxj w=1u l=1u
vd63d d63d 0 0.6 ac 1
vg63d g63d 0 -1 ac 0
vs63d s63d 0 0 ac 0
vb63d b63d 0 0 ac 0
m63g d63g g63g s63g b63g lxj w=1u l=1u
vd63g d63g 0 0.6 ac 0
vg63g g63g 0 -1 ac 1
vs63g s63g 0 0 ac 0
vb63g b63g 0 0 ac 0
m63s d63s g63s s63s b63s lxj w=1u l=1u
vd63s d63s 0 0.6 ac 0
vg63s g63s 0 -1 ac 0
vs63s s63s 0 0 ac 1
vb63s b63s 0 0 ac 0
m63b d63b g63b s63b b63b lxj w=1u l=1u
vd63b d63b 0 0.6 ac 0
vg63b g63b 0 -1 ac 0
vs63b s63b 0 0 ac 0
vb63b b63b 0 0 ac 1
* device x64 nopartition 0 -2 0
m64d d64d g64d s64d b64d nopartition w=1u l=1u
vd64d d64d 0 0 ac 1
vg64d g64d 0 -2 ac 0
vs64d s64d 0 0 ac 0
vb64d b64d 0 0 ac 0
m64g d64g g64g s64g b64g nopartition w=1u l=1u
vd64g d64g 0 0 ac 0
vg64g g64g 0 -2 ac 1
vs64g s64g 0 0 ac 0
vb64g b64g 0 0 ac 0
m64s d64s g64s s64s b64s nopartition w=1u l=1u
vd64s d64s 0 0 ac 0
vg64s g64s 0 -2 ac 0
vs64s s64s 0 0 ac 1
vb64s b64s 0 0 ac 0
m64b d64b g64b s64b b64b nopartition w=1u l=1u
vd64b d64b 0 0 ac 0
vg64b g64b 0 -2 ac 0
vs64b s64b 0 0 ac 0
vb64b b64b 0 0 ac 1
* device x65 nopartition 0 0 0
m65d d65d g65d s65d b65d nopartition w=1u l=1u
vd65d d65d 0 0 ac 1
vg65d g65d 0 0 ac 0
vs65d s65d 0 0 ac 0
vb65d b65d 0 0 ac 0
m65g d65g g65g s65g b65g nopartition w=1u l=1u
vd65g d65g 0 0 ac 0
vg65g g65g 0 0 ac 1
vs65g s65g 0 0 ac 0
vb65g b65g 0 0 ac 0
m65s d65s g65s s65s b65s nopartition w=1u l=1u
vd65s d65s 0 0 ac 0
vg65s g65s 0 0 ac 0
vs65s s65s 0 0 ac 1
vb65s b65s 0 0 ac 0
m65b d65b g65b s65b b65b nopartition w=1u l=1u
vd65b d65b 0 0 ac 0
vg65b g65b 0 0 ac 0
vs65b s65b 0 0 ac 0
vb65b b65b 0 0 ac 1
* device x66 nopartition 0 1.2 0
m66d d66d g66d s66d b66d nopartition w=1u l=1u
vd66d d66d 0 0 ac 1
vg66d g66d 0 1.2 ac 0
vs66d s66d 0 0 ac 0
vb66d b66d 0 0 ac 0
m66g d66g g66g s66g b66g nopartition w=1u l=1u
vd66g d66g 0 0 ac 0
vg66g g66g 0 1.2 ac 1
vs66g s66g 0 0 ac 0
vb66g b66g 0 0 ac 0
m66s d66s g66s s66s b66s nopartition w=1u l=1u
vd66s d66s 0 0 ac 0
vg66s g66s 0 1.2 ac 0
vs66s s66s 0 0 ac 1
vb66s b66s 0 0 ac 0
m66b d66b g66b s66b b66b nopartition w=1u l=1u
vd66b d66b 0 0 ac 0
vg66b g66b 0 1.2 ac 0
vs66b s66b 0 0 ac 0
vb66b b66b 0 0 ac 1
* device x67 nopartition 1.2 1.2 0
m67d d67d g67d s67d b67d nopartition w=1u l=1u
vd67d d67d 0 1.2 ac 1
vg67d g67d 0 1.2 ac 0
vs67d s67d 0 0 ac 0
vb67d b67d 0 0 ac 0
m67g d67g g67g s67g b67g nopartition w=1u l=1u
vd67g d67g 0 1.2 ac 0
vg67g g67g 0 1.2 ac 1
vs67g s67g 0 0 ac 0
vb67g b67g 0 0 ac 0
m67s d67s g67s s67s b67s nopartition w=1u l=1u
vd67s d67s 0 1.2 ac 0
vg67s g67s 0 1.2 ac 0
vs67s s67s 0 0 ac 1
vb67s b67s 0 0 ac 0
m67b d67b g67b s67b b67b nopartition w=1u l=1u
vd67b d67b 0 1.2 ac 0
vg67b g67b 0 1.2 ac 0
vs67b s67b 0 0 ac 0
vb67b b67b 0 0 ac 1
* device x68 nopartition 0.05 1 -0.5
m68d d68d g68d s68d b68d nopartition w=1u l=1u
vd68d d68d 0 0.05 ac 1
vg68d g68d 0 1 ac 0
vs68d s68d 0 0 ac 0
vb68d b68d 0 -0.5 ac 0
m68g d68g g68g s68g b68g nopartition w=1u l=1u
vd68g d68g 0 0.05 ac 0
vg68g g68g 0 1 ac 1
vs68g s68g 0 0 ac 0
vb68g b68g 0 -0.5 ac 0
m68s d68s g68s s68s b68s nopartition w=1u l=1u
vd68s d68s 0 0.05 ac 0
vg68s g68s 0 1 ac 0
vs68s s68s 0 0 ac 1
vb68s b68s 0 -0.5 ac 0
m68b d68b g68b s68b b68b nopartition w=1u l=1u
vd68b d68b 0 0.05 ac 0
vg68b g68b 0 1 ac 0
vs68b s68b 0 0 ac 0
vb68b b68b 0 -0.5 ac 1
* device x69 nopartition -1.2 0.5 0
m69d d69d g69d s69d b69d nopartition w=1u l=1u
vd69d d69d 0 -1.2 ac 1
vg69d g69d 0 0.5 ac 0
vs69d s69d 0 0 ac 0
vb69d b69d 0 0 ac 0
m69g d69g g69g s69g b69g nopartition w=1u l=1u
vd69g d69g 0 -1.2 ac 0
vg69g g69g 0 0.5 ac 1
vs69g s69g 0 0 ac 0
vb69g b69g 0 0 ac 0
m69s d69s g69s s69s b69s nopartition w=1u l=1u
vd69s d69s 0 -1.2 ac 0
vg69s g69s 0 0.5 ac 0
vs69s s69s 0 0 ac 1
vb69s b69s 0 0 ac 0
m69b d69b g69b s69b b69b nopartition w=1u l=1u
vd69b d69b 0 -1.2 ac 0
vg69b g69b 0 0.5 ac 0
vs69b s69b 0 0 ac 0
vb69b b69b 0 0 ac 1
* device x70 nopartition 0.6 -1 0
m70d d70d g70d s70d b70d nopartition w=1u l=1u
vd70d d70d 0 0.6 ac 1
vg70d g70d 0 -1 ac 0
vs70d s70d 0 0 ac 0
vb70d b70d 0 0 ac 0
m70g d70g g70g s70g b70g nopartition w=1u l=1u
vd70g d70g 0 0.6 ac 0
vg70g g70g 0 -1 ac 1
vs70g s70g 0 0 ac 0
vb70g b70g 0 0 ac 0
m70s d70s g70s s70s b70s nopartition w=1u l=1u
vd70s d70s 0 0.6 ac 0
vg70s g70s 0 -1 ac 0
vs70s s70s 0 0 ac 1
vb70s b70s 0 0 ac 0
m70b d70b g70b s70b b70b nopartition w=1u l=1u
vd70b d70b 0 0.6 ac 0
vg70b g70b 0 -1 ac 0
vs70b s70b 0 0 ac 0
vb70b b70b 0 0 ac 1
.end
