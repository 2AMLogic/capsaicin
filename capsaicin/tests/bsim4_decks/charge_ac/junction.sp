* Gate overlap, fringing and junction capacitance of junction cards by AC analysis at 1 MHz.
* reltol: 1e-3
* C[i][j] = -imag(i(v<i>_<device><j>)) / (2 pi f), the source of terminal j excited.
.model j nmos level=54 vth0=0.4 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.5 k2=0 lpe0=0 lpeb=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 paramchk=0 version=4.5 cjs=1e-3 cjsws=2e-10 cgso=2e-10 cgdo=3e-10 cgbo=4e-10 cgsl=1.5e-10 cgdl=2.5e-10 ckappas=0.6 ckappad=0.9 cf=1e-10
* device x1 j 0 -2 0
m1d d1d g1d s1d b1d j w=1u l=1u ad=1e-12 as=2e-12 pd=4e-6 ps=6e-6
vd1d d1d 0 0 ac 1
vg1d g1d 0 -2 ac 0
vs1d s1d 0 0 ac 0
vb1d b1d 0 0 ac 0
m1g d1g g1g s1g b1g j w=1u l=1u ad=1e-12 as=2e-12 pd=4e-6 ps=6e-6
vd1g d1g 0 0 ac 0
vg1g g1g 0 -2 ac 1
vs1g s1g 0 0 ac 0
vb1g b1g 0 0 ac 0
m1s d1s g1s s1s b1s j w=1u l=1u ad=1e-12 as=2e-12 pd=4e-6 ps=6e-6
vd1s d1s 0 0 ac 0
vg1s g1s 0 -2 ac 0
vs1s s1s 0 0 ac 1
vb1s b1s 0 0 ac 0
m1b d1b g1b s1b b1b j w=1u l=1u ad=1e-12 as=2e-12 pd=4e-6 ps=6e-6
vd1b d1b 0 0 ac 0
vg1b g1b 0 -2 ac 0
vs1b s1b 0 0 ac 0
vb1b b1b 0 0 ac 1
* device x2 j 0 0 0
m2d d2d g2d s2d b2d j w=1u l=1u ad=1e-12 as=2e-12 pd=4e-6 ps=6e-6
vd2d d2d 0 0 ac 1
vg2d g2d 0 0 ac 0
vs2d s2d 0 0 ac 0
vb2d b2d 0 0 ac 0
m2g d2g g2g s2g b2g j w=1u l=1u ad=1e-12 as=2e-12 pd=4e-6 ps=6e-6
vd2g d2g 0 0 ac 0
vg2g g2g 0 0 ac 1
vs2g s2g 0 0 ac 0
vb2g b2g 0 0 ac 0
m2s d2s g2s s2s b2s j w=1u l=1u ad=1e-12 as=2e-12 pd=4e-6 ps=6e-6
vd2s d2s 0 0 ac 0
vg2s g2s 0 0 ac 0
vs2s s2s 0 0 ac 1
vb2s b2s 0 0 ac 0
m2b d2b g2b s2b b2b j w=1u l=1u ad=1e-12 as=2e-12 pd=4e-6 ps=6e-6
vd2b d2b 0 0 ac 0
vg2b g2b 0 0 ac 0
vs2b s2b 0 0 ac 0
vb2b b2b 0 0 ac 1
* device x3 j 0 1.2 0
m3d d3d g3d s3d b3d j w=1u l=1u ad=1e-12 as=2e-12 pd=4e-6 ps=6e-6
vd3d d3d 0 0 ac 1
vg3d g3d 0 1.2 ac 0
vs3d s3d 0 0 ac 0
vb3d b3d 0 0 ac 0
m3g d3g g3g s3g b3g j w=1u l=1u ad=1e-12 as=2e-12 pd=4e-6 ps=6e-6
vd3g d3g 0 0 ac 0
vg3g g3g 0 1.2 ac 1
vs3g s3g 0 0 ac 0
vb3g b3g 0 0 ac 0
m3s d3s g3s s3s b3s j w=1u l=1u ad=1e-12 as=2e-12 pd=4e-6 ps=6e-6
vd3s d3s 0 0 ac 0
vg3s g3s 0 1.2 ac 0
vs3s s3s 0 0 ac 1
vb3s b3s 0 0 ac 0
m3b d3b g3b s3b b3b j w=1u l=1u ad=1e-12 as=2e-12 pd=4e-6 ps=6e-6
vd3b d3b 0 0 ac 0
vg3b g3b 0 1.2 ac 0
vs3b s3b 0 0 ac 0
vb3b b3b 0 0 ac 1
* device x4 j 1.2 1.2 0
m4d d4d g4d s4d b4d j w=1u l=1u ad=1e-12 as=2e-12 pd=4e-6 ps=6e-6
vd4d d4d 0 1.2 ac 1
vg4d g4d 0 1.2 ac 0
vs4d s4d 0 0 ac 0
vb4d b4d 0 0 ac 0
m4g d4g g4g s4g b4g j w=1u l=1u ad=1e-12 as=2e-12 pd=4e-6 ps=6e-6
vd4g d4g 0 1.2 ac 0
vg4g g4g 0 1.2 ac 1
vs4g s4g 0 0 ac 0
vb4g b4g 0 0 ac 0
m4s d4s g4s s4s b4s j w=1u l=1u ad=1e-12 as=2e-12 pd=4e-6 ps=6e-6
vd4s d4s 0 1.2 ac 0
vg4s g4s 0 1.2 ac 0
vs4s s4s 0 0 ac 1
vb4s b4s 0 0 ac 0
m4b d4b g4b s4b b4b j w=1u l=1u ad=1e-12 as=2e-12 pd=4e-6 ps=6e-6
vd4b d4b 0 1.2 ac 0
vg4b g4b 0 1.2 ac 0
vs4b s4b 0 0 ac 0
vb4b b4b 0 0 ac 1
* device x5 j 0.05 1 -0.5
m5d d5d g5d s5d b5d j w=1u l=1u ad=1e-12 as=2e-12 pd=4e-6 ps=6e-6
vd5d d5d 0 0.05 ac 1
vg5d g5d 0 1 ac 0
vs5d s5d 0 0 ac 0
vb5d b5d 0 -0.5 ac 0
m5g d5g g5g s5g b5g j w=1u l=1u ad=1e-12 as=2e-12 pd=4e-6 ps=6e-6
vd5g d5g 0 0.05 ac 0
vg5g g5g 0 1 ac 1
vs5g s5g 0 0 ac 0
vb5g b5g 0 -0.5 ac 0
m5s d5s g5s s5s b5s j w=1u l=1u ad=1e-12 as=2e-12 pd=4e-6 ps=6e-6
vd5s d5s 0 0.05 ac 0
vg5s g5s 0 1 ac 0
vs5s s5s 0 0 ac 1
vb5s b5s 0 -0.5 ac 0
m5b d5b g5b s5b b5b j w=1u l=1u ad=1e-12 as=2e-12 pd=4e-6 ps=6e-6
vd5b d5b 0 0.05 ac 0
vg5b g5b 0 1 ac 0
vs5b s5b 0 0 ac 0
vb5b b5b 0 -0.5 ac 1
* device x6 j -1.2 0.5 0
m6d d6d g6d s6d b6d j w=1u l=1u ad=1e-12 as=2e-12 pd=4e-6 ps=6e-6
vd6d d6d 0 -1.2 ac 1
vg6d g6d 0 0.5 ac 0
vs6d s6d 0 0 ac 0
vb6d b6d 0 0 ac 0
m6g d6g g6g s6g b6g j w=1u l=1u ad=1e-12 as=2e-12 pd=4e-6 ps=6e-6
vd6g d6g 0 -1.2 ac 0
vg6g g6g 0 0.5 ac 1
vs6g s6g 0 0 ac 0
vb6g b6g 0 0 ac 0
m6s d6s g6s s6s b6s j w=1u l=1u ad=1e-12 as=2e-12 pd=4e-6 ps=6e-6
vd6s d6s 0 -1.2 ac 0
vg6s g6s 0 0.5 ac 0
vs6s s6s 0 0 ac 1
vb6s b6s 0 0 ac 0
m6b d6b g6b s6b b6b j w=1u l=1u ad=1e-12 as=2e-12 pd=4e-6 ps=6e-6
vd6b d6b 0 -1.2 ac 0
vg6b g6b 0 0.5 ac 0
vs6b s6b 0 0 ac 0
vb6b b6b 0 0 ac 1
* device x7 j 0.6 -1 0
m7d d7d g7d s7d b7d j w=1u l=1u ad=1e-12 as=2e-12 pd=4e-6 ps=6e-6
vd7d d7d 0 0.6 ac 1
vg7d g7d 0 -1 ac 0
vs7d s7d 0 0 ac 0
vb7d b7d 0 0 ac 0
m7g d7g g7g s7g b7g j w=1u l=1u ad=1e-12 as=2e-12 pd=4e-6 ps=6e-6
vd7g d7g 0 0.6 ac 0
vg7g g7g 0 -1 ac 1
vs7g s7g 0 0 ac 0
vb7g b7g 0 0 ac 0
m7s d7s g7s s7s b7s j w=1u l=1u ad=1e-12 as=2e-12 pd=4e-6 ps=6e-6
vd7s d7s 0 0.6 ac 0
vg7s g7s 0 -1 ac 0
vs7s s7s 0 0 ac 1
vb7s b7s 0 0 ac 0
m7b d7b g7b s7b b7b j w=1u l=1u ad=1e-12 as=2e-12 pd=4e-6 ps=6e-6
vd7b d7b 0 0.6 ac 0
vg7b g7b 0 -1 ac 0
vs7b s7b 0 0 ac 0
vb7b b7b 0 0 ac 1
.end
