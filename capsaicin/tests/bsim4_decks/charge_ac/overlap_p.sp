* Gate overlap, fringing and junction capacitance of overlap_p cards by AC analysis at 1 MHz.
* reltol: 1e-3
* C[i][j] = -imag(i(v<i>_<device><j>)) / (2 pi f), the source of terminal j excited.
.model p pmos level=54 vth0=0.4 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.5 k2=0 lpe0=0 lpeb=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 paramchk=0 version=4.5 vth0=-0.4 cgso=2e-10 cgdo=3e-10 cgbo=4e-10 cgsl=1.5e-10 cgdl=2.5e-10 ckappas=0.6 ckappad=0.9 cf=1e-10
.model ppoly pmos level=54 vth0=0.4 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.5 k2=0 lpe0=0 lpeb=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 paramchk=0 version=4.5 vth0=-0.4 ngate=1e20
* device x1 p 0 2 0
m1d d1d g1d s1d b1d p w=1u l=1u
vd1d d1d 0 0 ac 1
vg1d g1d 0 2 ac 0
vs1d s1d 0 0 ac 0
vb1d b1d 0 0 ac 0
m1g d1g g1g s1g b1g p w=1u l=1u
vd1g d1g 0 0 ac 0
vg1g g1g 0 2 ac 1
vs1g s1g 0 0 ac 0
vb1g b1g 0 0 ac 0
m1s d1s g1s s1s b1s p w=1u l=1u
vd1s d1s 0 0 ac 0
vg1s g1s 0 2 ac 0
vs1s s1s 0 0 ac 1
vb1s b1s 0 0 ac 0
m1b d1b g1b s1b b1b p w=1u l=1u
vd1b d1b 0 0 ac 0
vg1b g1b 0 2 ac 0
vs1b s1b 0 0 ac 0
vb1b b1b 0 0 ac 1
* device x2 p 0 0 0
m2d d2d g2d s2d b2d p w=1u l=1u
vd2d d2d 0 0 ac 1
vg2d g2d 0 0 ac 0
vs2d s2d 0 0 ac 0
vb2d b2d 0 0 ac 0
m2g d2g g2g s2g b2g p w=1u l=1u
vd2g d2g 0 0 ac 0
vg2g g2g 0 0 ac 1
vs2g s2g 0 0 ac 0
vb2g b2g 0 0 ac 0
m2s d2s g2s s2s b2s p w=1u l=1u
vd2s d2s 0 0 ac 0
vg2s g2s 0 0 ac 0
vs2s s2s 0 0 ac 1
vb2s b2s 0 0 ac 0
m2b d2b g2b s2b b2b p w=1u l=1u
vd2b d2b 0 0 ac 0
vg2b g2b 0 0 ac 0
vs2b s2b 0 0 ac 0
vb2b b2b 0 0 ac 1
* device x3 p 0 -1.2 0
m3d d3d g3d s3d b3d p w=1u l=1u
vd3d d3d 0 0 ac 1
vg3d g3d 0 -1.2 ac 0
vs3d s3d 0 0 ac 0
vb3d b3d 0 0 ac 0
m3g d3g g3g s3g b3g p w=1u l=1u
vd3g d3g 0 0 ac 0
vg3g g3g 0 -1.2 ac 1
vs3g s3g 0 0 ac 0
vb3g b3g 0 0 ac 0
m3s d3s g3s s3s b3s p w=1u l=1u
vd3s d3s 0 0 ac 0
vg3s g3s 0 -1.2 ac 0
vs3s s3s 0 0 ac 1
vb3s b3s 0 0 ac 0
m3b d3b g3b s3b b3b p w=1u l=1u
vd3b d3b 0 0 ac 0
vg3b g3b 0 -1.2 ac 0
vs3b s3b 0 0 ac 0
vb3b b3b 0 0 ac 1
* device x4 p -1.2 -1.2 0
m4d d4d g4d s4d b4d p w=1u l=1u
vd4d d4d 0 -1.2 ac 1
vg4d g4d 0 -1.2 ac 0
vs4d s4d 0 0 ac 0
vb4d b4d 0 0 ac 0
m4g d4g g4g s4g b4g p w=1u l=1u
vd4g d4g 0 -1.2 ac 0
vg4g g4g 0 -1.2 ac 1
vs4g s4g 0 0 ac 0
vb4g b4g 0 0 ac 0
m4s d4s g4s s4s b4s p w=1u l=1u
vd4s d4s 0 -1.2 ac 0
vg4s g4s 0 -1.2 ac 0
vs4s s4s 0 0 ac 1
vb4s b4s 0 0 ac 0
m4b d4b g4b s4b b4b p w=1u l=1u
vd4b d4b 0 -1.2 ac 0
vg4b g4b 0 -1.2 ac 0
vs4b s4b 0 0 ac 0
vb4b b4b 0 0 ac 1
* device x5 p -0.05 -1 0.5
m5d d5d g5d s5d b5d p w=1u l=1u
vd5d d5d 0 -0.05 ac 1
vg5d g5d 0 -1 ac 0
vs5d s5d 0 0 ac 0
vb5d b5d 0 0.5 ac 0
m5g d5g g5g s5g b5g p w=1u l=1u
vd5g d5g 0 -0.05 ac 0
vg5g g5g 0 -1 ac 1
vs5g s5g 0 0 ac 0
vb5g b5g 0 0.5 ac 0
m5s d5s g5s s5s b5s p w=1u l=1u
vd5s d5s 0 -0.05 ac 0
vg5s g5s 0 -1 ac 0
vs5s s5s 0 0 ac 1
vb5s b5s 0 0.5 ac 0
m5b d5b g5b s5b b5b p w=1u l=1u
vd5b d5b 0 -0.05 ac 0
vg5b g5b 0 -1 ac 0
vs5b s5b 0 0 ac 0
vb5b b5b 0 0.5 ac 1
* device x6 p 1.2 -0.5 0
m6d d6d g6d s6d b6d p w=1u l=1u
vd6d d6d 0 1.2 ac 1
vg6d g6d 0 -0.5 ac 0
vs6d s6d 0 0 ac 0
vb6d b6d 0 0 ac 0
m6g d6g g6g s6g b6g p w=1u l=1u
vd6g d6g 0 1.2 ac 0
vg6g g6g 0 -0.5 ac 1
vs6g s6g 0 0 ac 0
vb6g b6g 0 0 ac 0
m6s d6s g6s s6s b6s p w=1u l=1u
vd6s d6s 0 1.2 ac 0
vg6s g6s 0 -0.5 ac 0
vs6s s6s 0 0 ac 1
vb6s b6s 0 0 ac 0
m6b d6b g6b s6b b6b p w=1u l=1u
vd6b d6b 0 1.2 ac 0
vg6b g6b 0 -0.5 ac 0
vs6b s6b 0 0 ac 0
vb6b b6b 0 0 ac 1
* device x7 p -0.6 1 0
m7d d7d g7d s7d b7d p w=1u l=1u
vd7d d7d 0 -0.6 ac 1
vg7d g7d 0 1 ac 0
vs7d s7d 0 0 ac 0
vb7d b7d 0 0 ac 0
m7g d7g g7g s7g b7g p w=1u l=1u
vd7g d7g 0 -0.6 ac 0
vg7g g7g 0 1 ac 1
vs7g s7g 0 0 ac 0
vb7g b7g 0 0 ac 0
m7s d7s g7s s7s b7s p w=1u l=1u
vd7s d7s 0 -0.6 ac 0
vg7s g7s 0 1 ac 0
vs7s s7s 0 0 ac 1
vb7s b7s 0 0 ac 0
m7b d7b g7b s7b b7b p w=1u l=1u
vd7b d7b 0 -0.6 ac 0
vg7b g7b 0 1 ac 0
vs7b s7b 0 0 ac 0
vb7b b7b 0 0 ac 1
* device x8 ppoly 0 2 0
m8d d8d g8d s8d b8d ppoly w=1u l=1u
vd8d d8d 0 0 ac 1
vg8d g8d 0 2 ac 0
vs8d s8d 0 0 ac 0
vb8d b8d 0 0 ac 0
m8g d8g g8g s8g b8g ppoly w=1u l=1u
vd8g d8g 0 0 ac 0
vg8g g8g 0 2 ac 1
vs8g s8g 0 0 ac 0
vb8g b8g 0 0 ac 0
m8s d8s g8s s8s b8s ppoly w=1u l=1u
vd8s d8s 0 0 ac 0
vg8s g8s 0 2 ac 0
vs8s s8s 0 0 ac 1
vb8s b8s 0 0 ac 0
m8b d8b g8b s8b b8b ppoly w=1u l=1u
vd8b d8b 0 0 ac 0
vg8b g8b 0 2 ac 0
vs8b s8b 0 0 ac 0
vb8b b8b 0 0 ac 1
* device x9 ppoly 0 0 0
m9d d9d g9d s9d b9d ppoly w=1u l=1u
vd9d d9d 0 0 ac 1
vg9d g9d 0 0 ac 0
vs9d s9d 0 0 ac 0
vb9d b9d 0 0 ac 0
m9g d9g g9g s9g b9g ppoly w=1u l=1u
vd9g d9g 0 0 ac 0
vg9g g9g 0 0 ac 1
vs9g s9g 0 0 ac 0
vb9g b9g 0 0 ac 0
m9s d9s g9s s9s b9s ppoly w=1u l=1u
vd9s d9s 0 0 ac 0
vg9s g9s 0 0 ac 0
vs9s s9s 0 0 ac 1
vb9s b9s 0 0 ac 0
m9b d9b g9b s9b b9b ppoly w=1u l=1u
vd9b d9b 0 0 ac 0
vg9b g9b 0 0 ac 0
vs9b s9b 0 0 ac 0
vb9b b9b 0 0 ac 1
* device x10 ppoly 0 -1.2 0
m10d d10d g10d s10d b10d ppoly w=1u l=1u
vd10d d10d 0 0 ac 1
vg10d g10d 0 -1.2 ac 0
vs10d s10d 0 0 ac 0
vb10d b10d 0 0 ac 0
m10g d10g g10g s10g b10g ppoly w=1u l=1u
vd10g d10g 0 0 ac 0
vg10g g10g 0 -1.2 ac 1
vs10g s10g 0 0 ac 0
vb10g b10g 0 0 ac 0
m10s d10s g10s s10s b10s ppoly w=1u l=1u
vd10s d10s 0 0 ac 0
vg10s g10s 0 -1.2 ac 0
vs10s s10s 0 0 ac 1
vb10s b10s 0 0 ac 0
m10b d10b g10b s10b b10b ppoly w=1u l=1u
vd10b d10b 0 0 ac 0
vg10b g10b 0 -1.2 ac 0
vs10b s10b 0 0 ac 0
vb10b b10b 0 0 ac 1
* device x11 ppoly -1.2 -1.2 0
m11d d11d g11d s11d b11d ppoly w=1u l=1u
vd11d d11d 0 -1.2 ac 1
vg11d g11d 0 -1.2 ac 0
vs11d s11d 0 0 ac 0
vb11d b11d 0 0 ac 0
m11g d11g g11g s11g b11g ppoly w=1u l=1u
vd11g d11g 0 -1.2 ac 0
vg11g g11g 0 -1.2 ac 1
vs11g s11g 0 0 ac 0
vb11g b11g 0 0 ac 0
m11s d11s g11s s11s b11s ppoly w=1u l=1u
vd11s d11s 0 -1.2 ac 0
vg11s g11s 0 -1.2 ac 0
vs11s s11s 0 0 ac 1
vb11s b11s 0 0 ac 0
m11b d11b g11b s11b b11b ppoly w=1u l=1u
vd11b d11b 0 -1.2 ac 0
vg11b g11b 0 -1.2 ac 0
vs11b s11b 0 0 ac 0
vb11b b11b 0 0 ac 1
* device x12 ppoly -0.05 -1 0.5
m12d d12d g12d s12d b12d ppoly w=1u l=1u
vd12d d12d 0 -0.05 ac 1
vg12d g12d 0 -1 ac 0
vs12d s12d 0 0 ac 0
vb12d b12d 0 0.5 ac 0
m12g d12g g12g s12g b12g ppoly w=1u l=1u
vd12g d12g 0 -0.05 ac 0
vg12g g12g 0 -1 ac 1
vs12g s12g 0 0 ac 0
vb12g b12g 0 0.5 ac 0
m12s d12s g12s s12s b12s ppoly w=1u l=1u
vd12s d12s 0 -0.05 ac 0
vg12s g12s 0 -1 ac 0
vs12s s12s 0 0 ac 1
vb12s b12s 0 0.5 ac 0
m12b d12b g12b s12b b12b ppoly w=1u l=1u
vd12b d12b 0 -0.05 ac 0
vg12b g12b 0 -1 ac 0
vs12b s12b 0 0 ac 0
vb12b b12b 0 0.5 ac 1
* device x13 ppoly 1.2 -0.5 0
m13d d13d g13d s13d b13d ppoly w=1u l=1u
vd13d d13d 0 1.2 ac 1
vg13d g13d 0 -0.5 ac 0
vs13d s13d 0 0 ac 0
vb13d b13d 0 0 ac 0
m13g d13g g13g s13g b13g ppoly w=1u l=1u
vd13g d13g 0 1.2 ac 0
vg13g g13g 0 -0.5 ac 1
vs13g s13g 0 0 ac 0
vb13g b13g 0 0 ac 0
m13s d13s g13s s13s b13s ppoly w=1u l=1u
vd13s d13s 0 1.2 ac 0
vg13s g13s 0 -0.5 ac 0
vs13s s13s 0 0 ac 1
vb13s b13s 0 0 ac 0
m13b d13b g13b s13b b13b ppoly w=1u l=1u
vd13b d13b 0 1.2 ac 0
vg13b g13b 0 -0.5 ac 0
vs13b s13b 0 0 ac 0
vb13b b13b 0 0 ac 1
* device x14 ppoly -0.6 1 0
m14d d14d g14d s14d b14d ppoly w=1u l=1u
vd14d d14d 0 -0.6 ac 1
vg14d g14d 0 1 ac 0
vs14d s14d 0 0 ac 0
vb14d b14d 0 0 ac 0
m14g d14g g14g s14g b14g ppoly w=1u l=1u
vd14g d14g 0 -0.6 ac 0
vg14g g14g 0 1 ac 1
vs14g s14g 0 0 ac 0
vb14g b14g 0 0 ac 0
m14s d14s g14s s14s b14s ppoly w=1u l=1u
vd14s d14s 0 -0.6 ac 0
vg14s g14s 0 1 ac 0
vs14s s14s 0 0 ac 1
vb14s b14s 0 0 ac 0
m14b d14b g14b s14b b14b ppoly w=1u l=1u
vd14b d14b 0 -0.6 ac 0
vg14b g14b 0 1 ac 0
vs14b s14b 0 0 ac 0
vb14b b14b 0 0 ac 1
.end
