* Admittance of the pinned sky130 RF wrappers by AC analysis at 1 MHz and 1 GHz.
* reltol: 1e-3
* C[i][j] = -imag(i(v<i>_<device><j>)) / (2 pi f), G[i][j] = -real(i(v<i>_<device><j>)).
.lib "$CAPSAICIN_PDK_SKY130/models/sky130.lib.spice" tt
.temp 27
* device x1 sky130_fd_pr__rf_nfet_01v8_bM02 0.05 1.2 -0.001
x1d d1d g1d s1d b1d sky130_fd_pr__rf_nfet_01v8_bM02 ad=0.231 pd=1.93 as=0.462 ps=3.86 w=1.65 l=0.15 m=2 nrd=72.80 nrs=36.40
vd1d d1d 0 0.05 ac 1
vg1d g1d 0 1.2 ac 0
vs1d s1d 0 0 ac 0
vb1d b1d 0 -0.001 ac 0
x1g d1g g1g s1g b1g sky130_fd_pr__rf_nfet_01v8_bM02 ad=0.231 pd=1.93 as=0.462 ps=3.86 w=1.65 l=0.15 m=2 nrd=72.80 nrs=36.40
vd1g d1g 0 0.05 ac 0
vg1g g1g 0 1.2 ac 1
vs1g s1g 0 0 ac 0
vb1g b1g 0 -0.001 ac 0
x1s d1s g1s s1s b1s sky130_fd_pr__rf_nfet_01v8_bM02 ad=0.231 pd=1.93 as=0.462 ps=3.86 w=1.65 l=0.15 m=2 nrd=72.80 nrs=36.40
vd1s d1s 0 0.05 ac 0
vg1s g1s 0 1.2 ac 0
vs1s s1s 0 0 ac 1
vb1s b1s 0 -0.001 ac 0
x1b d1b g1b s1b b1b sky130_fd_pr__rf_nfet_01v8_bM02 ad=0.231 pd=1.93 as=0.462 ps=3.86 w=1.65 l=0.15 m=2 nrd=72.80 nrs=36.40
vd1b d1b 0 0.05 ac 0
vg1b g1b 0 1.2 ac 0
vs1b s1b 0 0 ac 0
vb1b b1b 0 -0.001 ac 1
* device x2 sky130_fd_pr__rf_nfet_01v8_bM02 0.6 0.9 -0.5
x2d d2d g2d s2d b2d sky130_fd_pr__rf_nfet_01v8_bM02 ad=0.231 pd=1.93 as=0.462 ps=3.86 w=1.65 l=0.15 m=2 nrd=72.80 nrs=36.40
vd2d d2d 0 0.6 ac 1
vg2d g2d 0 0.9 ac 0
vs2d s2d 0 0 ac 0
vb2d b2d 0 -0.5 ac 0
x2g d2g g2g s2g b2g sky130_fd_pr__rf_nfet_01v8_bM02 ad=0.231 pd=1.93 as=0.462 ps=3.86 w=1.65 l=0.15 m=2 nrd=72.80 nrs=36.40
vd2g d2g 0 0.6 ac 0
vg2g g2g 0 0.9 ac 1
vs2g s2g 0 0 ac 0
vb2g b2g 0 -0.5 ac 0
x2s d2s g2s s2s b2s sky130_fd_pr__rf_nfet_01v8_bM02 ad=0.231 pd=1.93 as=0.462 ps=3.86 w=1.65 l=0.15 m=2 nrd=72.80 nrs=36.40
vd2s d2s 0 0.6 ac 0
vg2s g2s 0 0.9 ac 0
vs2s s2s 0 0 ac 1
vb2s b2s 0 -0.5 ac 0
x2b d2b g2b s2b b2b sky130_fd_pr__rf_nfet_01v8_bM02 ad=0.231 pd=1.93 as=0.462 ps=3.86 w=1.65 l=0.15 m=2 nrd=72.80 nrs=36.40
vd2b d2b 0 0.6 ac 0
vg2b g2b 0 0.9 ac 0
vs2b s2b 0 0 ac 0
vb2b b2b 0 -0.5 ac 1
* device x3 sky130_fd_pr__rf_nfet_01v8_bM02 1.8 1.2 -0.001
x3d d3d g3d s3d b3d sky130_fd_pr__rf_nfet_01v8_bM02 ad=0.231 pd=1.93 as=0.462 ps=3.86 w=1.65 l=0.15 m=2 nrd=72.80 nrs=36.40
vd3d d3d 0 1.8 ac 1
vg3d g3d 0 1.2 ac 0
vs3d s3d 0 0 ac 0
vb3d b3d 0 -0.001 ac 0
x3g d3g g3g s3g b3g sky130_fd_pr__rf_nfet_01v8_bM02 ad=0.231 pd=1.93 as=0.462 ps=3.86 w=1.65 l=0.15 m=2 nrd=72.80 nrs=36.40
vd3g d3g 0 1.8 ac 0
vg3g g3g 0 1.2 ac 1
vs3g s3g 0 0 ac 0
vb3g b3g 0 -0.001 ac 0
x3s d3s g3s s3s b3s sky130_fd_pr__rf_nfet_01v8_bM02 ad=0.231 pd=1.93 as=0.462 ps=3.86 w=1.65 l=0.15 m=2 nrd=72.80 nrs=36.40
vd3s d3s 0 1.8 ac 0
vg3s g3s 0 1.2 ac 0
vs3s s3s 0 0 ac 1
vb3s b3s 0 -0.001 ac 0
x3b d3b g3b s3b b3b sky130_fd_pr__rf_nfet_01v8_bM02 ad=0.231 pd=1.93 as=0.462 ps=3.86 w=1.65 l=0.15 m=2 nrd=72.80 nrs=36.40
vd3b d3b 0 1.8 ac 0
vg3b g3b 0 1.2 ac 0
vs3b s3b 0 0 ac 0
vb3b b3b 0 -0.001 ac 1
* device x4 sky130_fd_pr__rf_nfet_01v8_bM02 1.8 1.8 -0.9
x4d d4d g4d s4d b4d sky130_fd_pr__rf_nfet_01v8_bM02 ad=0.231 pd=1.93 as=0.462 ps=3.86 w=1.65 l=0.15 m=2 nrd=72.80 nrs=36.40
vd4d d4d 0 1.8 ac 1
vg4d g4d 0 1.8 ac 0
vs4d s4d 0 0 ac 0
vb4d b4d 0 -0.9 ac 0
x4g d4g g4g s4g b4g sky130_fd_pr__rf_nfet_01v8_bM02 ad=0.231 pd=1.93 as=0.462 ps=3.86 w=1.65 l=0.15 m=2 nrd=72.80 nrs=36.40
vd4g d4g 0 1.8 ac 0
vg4g g4g 0 1.8 ac 1
vs4g s4g 0 0 ac 0
vb4g b4g 0 -0.9 ac 0
x4s d4s g4s s4s b4s sky130_fd_pr__rf_nfet_01v8_bM02 ad=0.231 pd=1.93 as=0.462 ps=3.86 w=1.65 l=0.15 m=2 nrd=72.80 nrs=36.40
vd4s d4s 0 1.8 ac 0
vg4s g4s 0 1.8 ac 0
vs4s s4s 0 0 ac 1
vb4s b4s 0 -0.9 ac 0
x4b d4b g4b s4b b4b sky130_fd_pr__rf_nfet_01v8_bM02 ad=0.231 pd=1.93 as=0.462 ps=3.86 w=1.65 l=0.15 m=2 nrd=72.80 nrs=36.40
vd4b d4b 0 1.8 ac 0
vg4b g4b 0 1.8 ac 0
vs4b s4b 0 0 ac 0
vb4b b4b 0 -0.9 ac 1
* device x5 sky130_fd_pr__rf_nfet_01v8_bM02 1.2 0.5 -0.001
x5d d5d g5d s5d b5d sky130_fd_pr__rf_nfet_01v8_bM02 ad=0.231 pd=1.93 as=0.462 ps=3.86 w=1.65 l=0.15 m=2 nrd=72.80 nrs=36.40
vd5d d5d 0 1.2 ac 1
vg5d g5d 0 0.5 ac 0
vs5d s5d 0 0 ac 0
vb5d b5d 0 -0.001 ac 0
x5g d5g g5g s5g b5g sky130_fd_pr__rf_nfet_01v8_bM02 ad=0.231 pd=1.93 as=0.462 ps=3.86 w=1.65 l=0.15 m=2 nrd=72.80 nrs=36.40
vd5g d5g 0 1.2 ac 0
vg5g g5g 0 0.5 ac 1
vs5g s5g 0 0 ac 0
vb5g b5g 0 -0.001 ac 0
x5s d5s g5s s5s b5s sky130_fd_pr__rf_nfet_01v8_bM02 ad=0.231 pd=1.93 as=0.462 ps=3.86 w=1.65 l=0.15 m=2 nrd=72.80 nrs=36.40
vd5s d5s 0 1.2 ac 0
vg5s g5s 0 0.5 ac 0
vs5s s5s 0 0 ac 1
vb5s b5s 0 -0.001 ac 0
x5b d5b g5b s5b b5b sky130_fd_pr__rf_nfet_01v8_bM02 ad=0.231 pd=1.93 as=0.462 ps=3.86 w=1.65 l=0.15 m=2 nrd=72.80 nrs=36.40
vd5b d5b 0 1.2 ac 0
vg5b g5b 0 0.5 ac 0
vs5b s5b 0 0 ac 0
vb5b b5b 0 -0.001 ac 1
* device x6 sky130_fd_pr__rf_nfet_01v8_bM02 -0.6 1.2 -1
x6d d6d g6d s6d b6d sky130_fd_pr__rf_nfet_01v8_bM02 ad=0.231 pd=1.93 as=0.462 ps=3.86 w=1.65 l=0.15 m=2 nrd=72.80 nrs=36.40
vd6d d6d 0 -0.6 ac 1
vg6d g6d 0 1.2 ac 0
vs6d s6d 0 0 ac 0
vb6d b6d 0 -1 ac 0
x6g d6g g6g s6g b6g sky130_fd_pr__rf_nfet_01v8_bM02 ad=0.231 pd=1.93 as=0.462 ps=3.86 w=1.65 l=0.15 m=2 nrd=72.80 nrs=36.40
vd6g d6g 0 -0.6 ac 0
vg6g g6g 0 1.2 ac 1
vs6g s6g 0 0 ac 0
vb6g b6g 0 -1 ac 0
x6s d6s g6s s6s b6s sky130_fd_pr__rf_nfet_01v8_bM02 ad=0.231 pd=1.93 as=0.462 ps=3.86 w=1.65 l=0.15 m=2 nrd=72.80 nrs=36.40
vd6s d6s 0 -0.6 ac 0
vg6s g6s 0 1.2 ac 0
vs6s s6s 0 0 ac 1
vb6s b6s 0 -1 ac 0
x6b d6b g6b s6b b6b sky130_fd_pr__rf_nfet_01v8_bM02 ad=0.231 pd=1.93 as=0.462 ps=3.86 w=1.65 l=0.15 m=2 nrd=72.80 nrs=36.40
vd6b d6b 0 -0.6 ac 0
vg6b g6b 0 1.2 ac 0
vs6b s6b 0 0 ac 0
vb6b b6b 0 -1 ac 1
* device x7 sky130_fd_pr__rf_nfet_01v8_bM02 -1.2 1.8 -1.5
x7d d7d g7d s7d b7d sky130_fd_pr__rf_nfet_01v8_bM02 ad=0.231 pd=1.93 as=0.462 ps=3.86 w=1.65 l=0.15 m=2 nrd=72.80 nrs=36.40
vd7d d7d 0 -1.2 ac 1
vg7d g7d 0 1.8 ac 0
vs7d s7d 0 0 ac 0
vb7d b7d 0 -1.5 ac 0
x7g d7g g7g s7g b7g sky130_fd_pr__rf_nfet_01v8_bM02 ad=0.231 pd=1.93 as=0.462 ps=3.86 w=1.65 l=0.15 m=2 nrd=72.80 nrs=36.40
vd7g d7g 0 -1.2 ac 0
vg7g g7g 0 1.8 ac 1
vs7g s7g 0 0 ac 0
vb7g b7g 0 -1.5 ac 0
x7s d7s g7s s7s b7s sky130_fd_pr__rf_nfet_01v8_bM02 ad=0.231 pd=1.93 as=0.462 ps=3.86 w=1.65 l=0.15 m=2 nrd=72.80 nrs=36.40
vd7s d7s 0 -1.2 ac 0
vg7s g7s 0 1.8 ac 0
vs7s s7s 0 0 ac 1
vb7s b7s 0 -1.5 ac 0
x7b d7b g7b s7b b7b sky130_fd_pr__rf_nfet_01v8_bM02 ad=0.231 pd=1.93 as=0.462 ps=3.86 w=1.65 l=0.15 m=2 nrd=72.80 nrs=36.40
vd7b d7b 0 -1.2 ac 0
vg7b g7b 0 1.8 ac 0
vs7b s7b 0 0 ac 0
vb7b b7b 0 -1.5 ac 1
* device x8 sky130_fd_pr__rf_pfet_01v8_bM02 -0.05 -1.2 0.001
x8d d8d g8d s8d b8d sky130_fd_pr__rf_pfet_01v8_bM02 ad=0.231 pd=1.93 as=0.462 ps=3.86 w=1.65 l=0.15 m=2 nrd=240.00 nrs=120.00
vd8d d8d 0 -0.05 ac 1
vg8d g8d 0 -1.2 ac 0
vs8d s8d 0 0 ac 0
vb8d b8d 0 0.001 ac 0
x8g d8g g8g s8g b8g sky130_fd_pr__rf_pfet_01v8_bM02 ad=0.231 pd=1.93 as=0.462 ps=3.86 w=1.65 l=0.15 m=2 nrd=240.00 nrs=120.00
vd8g d8g 0 -0.05 ac 0
vg8g g8g 0 -1.2 ac 1
vs8g s8g 0 0 ac 0
vb8g b8g 0 0.001 ac 0
x8s d8s g8s s8s b8s sky130_fd_pr__rf_pfet_01v8_bM02 ad=0.231 pd=1.93 as=0.462 ps=3.86 w=1.65 l=0.15 m=2 nrd=240.00 nrs=120.00
vd8s d8s 0 -0.05 ac 0
vg8s g8s 0 -1.2 ac 0
vs8s s8s 0 0 ac 1
vb8s b8s 0 0.001 ac 0
x8b d8b g8b s8b b8b sky130_fd_pr__rf_pfet_01v8_bM02 ad=0.231 pd=1.93 as=0.462 ps=3.86 w=1.65 l=0.15 m=2 nrd=240.00 nrs=120.00
vd8b d8b 0 -0.05 ac 0
vg8b g8b 0 -1.2 ac 0
vs8b s8b 0 0 ac 0
vb8b b8b 0 0.001 ac 1
* device x9 sky130_fd_pr__rf_pfet_01v8_bM02 -0.6 -0.9 0.5
x9d d9d g9d s9d b9d sky130_fd_pr__rf_pfet_01v8_bM02 ad=0.231 pd=1.93 as=0.462 ps=3.86 w=1.65 l=0.15 m=2 nrd=240.00 nrs=120.00
vd9d d9d 0 -0.6 ac 1
vg9d g9d 0 -0.9 ac 0
vs9d s9d 0 0 ac 0
vb9d b9d 0 0.5 ac 0
x9g d9g g9g s9g b9g sky130_fd_pr__rf_pfet_01v8_bM02 ad=0.231 pd=1.93 as=0.462 ps=3.86 w=1.65 l=0.15 m=2 nrd=240.00 nrs=120.00
vd9g d9g 0 -0.6 ac 0
vg9g g9g 0 -0.9 ac 1
vs9g s9g 0 0 ac 0
vb9g b9g 0 0.5 ac 0
x9s d9s g9s s9s b9s sky130_fd_pr__rf_pfet_01v8_bM02 ad=0.231 pd=1.93 as=0.462 ps=3.86 w=1.65 l=0.15 m=2 nrd=240.00 nrs=120.00
vd9s d9s 0 -0.6 ac 0
vg9s g9s 0 -0.9 ac 0
vs9s s9s 0 0 ac 1
vb9s b9s 0 0.5 ac 0
x9b d9b g9b s9b b9b sky130_fd_pr__rf_pfet_01v8_bM02 ad=0.231 pd=1.93 as=0.462 ps=3.86 w=1.65 l=0.15 m=2 nrd=240.00 nrs=120.00
vd9b d9b 0 -0.6 ac 0
vg9b g9b 0 -0.9 ac 0
vs9b s9b 0 0 ac 0
vb9b b9b 0 0.5 ac 1
* device x10 sky130_fd_pr__rf_pfet_01v8_bM02 -1.8 -1.2 0.001
x10d d10d g10d s10d b10d sky130_fd_pr__rf_pfet_01v8_bM02 ad=0.231 pd=1.93 as=0.462 ps=3.86 w=1.65 l=0.15 m=2 nrd=240.00 nrs=120.00
vd10d d10d 0 -1.8 ac 1
vg10d g10d 0 -1.2 ac 0
vs10d s10d 0 0 ac 0
vb10d b10d 0 0.001 ac 0
x10g d10g g10g s10g b10g sky130_fd_pr__rf_pfet_01v8_bM02 ad=0.231 pd=1.93 as=0.462 ps=3.86 w=1.65 l=0.15 m=2 nrd=240.00 nrs=120.00
vd10g d10g 0 -1.8 ac 0
vg10g g10g 0 -1.2 ac 1
vs10g s10g 0 0 ac 0
vb10g b10g 0 0.001 ac 0
x10s d10s g10s s10s b10s sky130_fd_pr__rf_pfet_01v8_bM02 ad=0.231 pd=1.93 as=0.462 ps=3.86 w=1.65 l=0.15 m=2 nrd=240.00 nrs=120.00
vd10s d10s 0 -1.8 ac 0
vg10s g10s 0 -1.2 ac 0
vs10s s10s 0 0 ac 1
vb10s b10s 0 0.001 ac 0
x10b d10b g10b s10b b10b sky130_fd_pr__rf_pfet_01v8_bM02 ad=0.231 pd=1.93 as=0.462 ps=3.86 w=1.65 l=0.15 m=2 nrd=240.00 nrs=120.00
vd10b d10b 0 -1.8 ac 0
vg10b g10b 0 -1.2 ac 0
vs10b s10b 0 0 ac 0
vb10b b10b 0 0.001 ac 1
* device x11 sky130_fd_pr__rf_pfet_01v8_bM02 -1.8 -1.8 0.9
x11d d11d g11d s11d b11d sky130_fd_pr__rf_pfet_01v8_bM02 ad=0.231 pd=1.93 as=0.462 ps=3.86 w=1.65 l=0.15 m=2 nrd=240.00 nrs=120.00
vd11d d11d 0 -1.8 ac 1
vg11d g11d 0 -1.8 ac 0
vs11d s11d 0 0 ac 0
vb11d b11d 0 0.9 ac 0
x11g d11g g11g s11g b11g sky130_fd_pr__rf_pfet_01v8_bM02 ad=0.231 pd=1.93 as=0.462 ps=3.86 w=1.65 l=0.15 m=2 nrd=240.00 nrs=120.00
vd11g d11g 0 -1.8 ac 0
vg11g g11g 0 -1.8 ac 1
vs11g s11g 0 0 ac 0
vb11g b11g 0 0.9 ac 0
x11s d11s g11s s11s b11s sky130_fd_pr__rf_pfet_01v8_bM02 ad=0.231 pd=1.93 as=0.462 ps=3.86 w=1.65 l=0.15 m=2 nrd=240.00 nrs=120.00
vd11s d11s 0 -1.8 ac 0
vg11s g11s 0 -1.8 ac 0
vs11s s11s 0 0 ac 1
vb11s b11s 0 0.9 ac 0
x11b d11b g11b s11b b11b sky130_fd_pr__rf_pfet_01v8_bM02 ad=0.231 pd=1.93 as=0.462 ps=3.86 w=1.65 l=0.15 m=2 nrd=240.00 nrs=120.00
vd11b d11b 0 -1.8 ac 0
vg11b g11b 0 -1.8 ac 0
vs11b s11b 0 0 ac 0
vb11b b11b 0 0.9 ac 1
* device x12 sky130_fd_pr__rf_pfet_01v8_bM02 -1.2 -0.5 0.001
x12d d12d g12d s12d b12d sky130_fd_pr__rf_pfet_01v8_bM02 ad=0.231 pd=1.93 as=0.462 ps=3.86 w=1.65 l=0.15 m=2 nrd=240.00 nrs=120.00
vd12d d12d 0 -1.2 ac 1
vg12d g12d 0 -0.5 ac 0
vs12d s12d 0 0 ac 0
vb12d b12d 0 0.001 ac 0
x12g d12g g12g s12g b12g sky130_fd_pr__rf_pfet_01v8_bM02 ad=0.231 pd=1.93 as=0.462 ps=3.86 w=1.65 l=0.15 m=2 nrd=240.00 nrs=120.00
vd12g d12g 0 -1.2 ac 0
vg12g g12g 0 -0.5 ac 1
vs12g s12g 0 0 ac 0
vb12g b12g 0 0.001 ac 0
x12s d12s g12s s12s b12s sky130_fd_pr__rf_pfet_01v8_bM02 ad=0.231 pd=1.93 as=0.462 ps=3.86 w=1.65 l=0.15 m=2 nrd=240.00 nrs=120.00
vd12s d12s 0 -1.2 ac 0
vg12s g12s 0 -0.5 ac 0
vs12s s12s 0 0 ac 1
vb12s b12s 0 0.001 ac 0
x12b d12b g12b s12b b12b sky130_fd_pr__rf_pfet_01v8_bM02 ad=0.231 pd=1.93 as=0.462 ps=3.86 w=1.65 l=0.15 m=2 nrd=240.00 nrs=120.00
vd12b d12b 0 -1.2 ac 0
vg12b g12b 0 -0.5 ac 0
vs12b s12b 0 0 ac 0
vb12b b12b 0 0.001 ac 1
* device x13 sky130_fd_pr__rf_pfet_01v8_bM02 0.6 -1.2 1
x13d d13d g13d s13d b13d sky130_fd_pr__rf_pfet_01v8_bM02 ad=0.231 pd=1.93 as=0.462 ps=3.86 w=1.65 l=0.15 m=2 nrd=240.00 nrs=120.00
vd13d d13d 0 0.6 ac 1
vg13d g13d 0 -1.2 ac 0
vs13d s13d 0 0 ac 0
vb13d b13d 0 1 ac 0
x13g d13g g13g s13g b13g sky130_fd_pr__rf_pfet_01v8_bM02 ad=0.231 pd=1.93 as=0.462 ps=3.86 w=1.65 l=0.15 m=2 nrd=240.00 nrs=120.00
vd13g d13g 0 0.6 ac 0
vg13g g13g 0 -1.2 ac 1
vs13g s13g 0 0 ac 0
vb13g b13g 0 1 ac 0
x13s d13s g13s s13s b13s sky130_fd_pr__rf_pfet_01v8_bM02 ad=0.231 pd=1.93 as=0.462 ps=3.86 w=1.65 l=0.15 m=2 nrd=240.00 nrs=120.00
vd13s d13s 0 0.6 ac 0
vg13s g13s 0 -1.2 ac 0
vs13s s13s 0 0 ac 1
vb13s b13s 0 1 ac 0
x13b d13b g13b s13b b13b sky130_fd_pr__rf_pfet_01v8_bM02 ad=0.231 pd=1.93 as=0.462 ps=3.86 w=1.65 l=0.15 m=2 nrd=240.00 nrs=120.00
vd13b d13b 0 0.6 ac 0
vg13b g13b 0 -1.2 ac 0
vs13b s13b 0 0 ac 0
vb13b b13b 0 1 ac 1
* device x14 sky130_fd_pr__rf_pfet_01v8_bM02 1.2 -1.8 1.5
x14d d14d g14d s14d b14d sky130_fd_pr__rf_pfet_01v8_bM02 ad=0.231 pd=1.93 as=0.462 ps=3.86 w=1.65 l=0.15 m=2 nrd=240.00 nrs=120.00
vd14d d14d 0 1.2 ac 1
vg14d g14d 0 -1.8 ac 0
vs14d s14d 0 0 ac 0
vb14d b14d 0 1.5 ac 0
x14g d14g g14g s14g b14g sky130_fd_pr__rf_pfet_01v8_bM02 ad=0.231 pd=1.93 as=0.462 ps=3.86 w=1.65 l=0.15 m=2 nrd=240.00 nrs=120.00
vd14g d14g 0 1.2 ac 0
vg14g g14g 0 -1.8 ac 1
vs14g s14g 0 0 ac 0
vb14g b14g 0 1.5 ac 0
x14s d14s g14s s14s b14s sky130_fd_pr__rf_pfet_01v8_bM02 ad=0.231 pd=1.93 as=0.462 ps=3.86 w=1.65 l=0.15 m=2 nrd=240.00 nrs=120.00
vd14s d14s 0 1.2 ac 0
vg14s g14s 0 -1.8 ac 0
vs14s s14s 0 0 ac 1
vb14s b14s 0 1.5 ac 0
x14b d14b g14b s14b b14b sky130_fd_pr__rf_pfet_01v8_bM02 ad=0.231 pd=1.93 as=0.462 ps=3.86 w=1.65 l=0.15 m=2 nrd=240.00 nrs=120.00
vd14b d14b 0 1.2 ac 0
vg14b g14b 0 -1.8 ac 0
vs14b s14b 0 0 ac 0
vb14b b14b 0 1.5 ac 1
* device x15 sky130_fd_pr__rf_nfet_g5v0d10v5_bM04 0.05 1.2 -0.001
x15d d15d g15d s15d b15d sky130_fd_pr__rf_nfet_g5v0d10v5_bM04 ad=0.421 pd=3.29 as=0.63 ps=4.935 w=3.01 l=0.50 m=4 nrd=40.44 nrs=26.96
vd15d d15d 0 0.05 ac 1
vg15d g15d 0 1.2 ac 0
vs15d s15d 0 0 ac 0
vb15d b15d 0 -0.001 ac 0
x15g d15g g15g s15g b15g sky130_fd_pr__rf_nfet_g5v0d10v5_bM04 ad=0.421 pd=3.29 as=0.63 ps=4.935 w=3.01 l=0.50 m=4 nrd=40.44 nrs=26.96
vd15g d15g 0 0.05 ac 0
vg15g g15g 0 1.2 ac 1
vs15g s15g 0 0 ac 0
vb15g b15g 0 -0.001 ac 0
x15s d15s g15s s15s b15s sky130_fd_pr__rf_nfet_g5v0d10v5_bM04 ad=0.421 pd=3.29 as=0.63 ps=4.935 w=3.01 l=0.50 m=4 nrd=40.44 nrs=26.96
vd15s d15s 0 0.05 ac 0
vg15s g15s 0 1.2 ac 0
vs15s s15s 0 0 ac 1
vb15s b15s 0 -0.001 ac 0
x15b d15b g15b s15b b15b sky130_fd_pr__rf_nfet_g5v0d10v5_bM04 ad=0.421 pd=3.29 as=0.63 ps=4.935 w=3.01 l=0.50 m=4 nrd=40.44 nrs=26.96
vd15b d15b 0 0.05 ac 0
vg15b g15b 0 1.2 ac 0
vs15b s15b 0 0 ac 0
vb15b b15b 0 -0.001 ac 1
* device x16 sky130_fd_pr__rf_nfet_g5v0d10v5_bM04 0.6 0.9 -0.5
x16d d16d g16d s16d b16d sky130_fd_pr__rf_nfet_g5v0d10v5_bM04 ad=0.421 pd=3.29 as=0.63 ps=4.935 w=3.01 l=0.50 m=4 nrd=40.44 nrs=26.96
vd16d d16d 0 0.6 ac 1
vg16d g16d 0 0.9 ac 0
vs16d s16d 0 0 ac 0
vb16d b16d 0 -0.5 ac 0
x16g d16g g16g s16g b16g sky130_fd_pr__rf_nfet_g5v0d10v5_bM04 ad=0.421 pd=3.29 as=0.63 ps=4.935 w=3.01 l=0.50 m=4 nrd=40.44 nrs=26.96
vd16g d16g 0 0.6 ac 0
vg16g g16g 0 0.9 ac 1
vs16g s16g 0 0 ac 0
vb16g b16g 0 -0.5 ac 0
x16s d16s g16s s16s b16s sky130_fd_pr__rf_nfet_g5v0d10v5_bM04 ad=0.421 pd=3.29 as=0.63 ps=4.935 w=3.01 l=0.50 m=4 nrd=40.44 nrs=26.96
vd16s d16s 0 0.6 ac 0
vg16s g16s 0 0.9 ac 0
vs16s s16s 0 0 ac 1
vb16s b16s 0 -0.5 ac 0
x16b d16b g16b s16b b16b sky130_fd_pr__rf_nfet_g5v0d10v5_bM04 ad=0.421 pd=3.29 as=0.63 ps=4.935 w=3.01 l=0.50 m=4 nrd=40.44 nrs=26.96
vd16b d16b 0 0.6 ac 0
vg16b g16b 0 0.9 ac 0
vs16b s16b 0 0 ac 0
vb16b b16b 0 -0.5 ac 1
* device x17 sky130_fd_pr__rf_nfet_g5v0d10v5_bM04 1.8 1.2 -0.001
x17d d17d g17d s17d b17d sky130_fd_pr__rf_nfet_g5v0d10v5_bM04 ad=0.421 pd=3.29 as=0.63 ps=4.935 w=3.01 l=0.50 m=4 nrd=40.44 nrs=26.96
vd17d d17d 0 1.8 ac 1
vg17d g17d 0 1.2 ac 0
vs17d s17d 0 0 ac 0
vb17d b17d 0 -0.001 ac 0
x17g d17g g17g s17g b17g sky130_fd_pr__rf_nfet_g5v0d10v5_bM04 ad=0.421 pd=3.29 as=0.63 ps=4.935 w=3.01 l=0.50 m=4 nrd=40.44 nrs=26.96
vd17g d17g 0 1.8 ac 0
vg17g g17g 0 1.2 ac 1
vs17g s17g 0 0 ac 0
vb17g b17g 0 -0.001 ac 0
x17s d17s g17s s17s b17s sky130_fd_pr__rf_nfet_g5v0d10v5_bM04 ad=0.421 pd=3.29 as=0.63 ps=4.935 w=3.01 l=0.50 m=4 nrd=40.44 nrs=26.96
vd17s d17s 0 1.8 ac 0
vg17s g17s 0 1.2 ac 0
vs17s s17s 0 0 ac 1
vb17s b17s 0 -0.001 ac 0
x17b d17b g17b s17b b17b sky130_fd_pr__rf_nfet_g5v0d10v5_bM04 ad=0.421 pd=3.29 as=0.63 ps=4.935 w=3.01 l=0.50 m=4 nrd=40.44 nrs=26.96
vd17b d17b 0 1.8 ac 0
vg17b g17b 0 1.2 ac 0
vs17b s17b 0 0 ac 0
vb17b b17b 0 -0.001 ac 1
* device x18 sky130_fd_pr__rf_nfet_g5v0d10v5_bM04 1.8 1.8 -0.9
x18d d18d g18d s18d b18d sky130_fd_pr__rf_nfet_g5v0d10v5_bM04 ad=0.421 pd=3.29 as=0.63 ps=4.935 w=3.01 l=0.50 m=4 nrd=40.44 nrs=26.96
vd18d d18d 0 1.8 ac 1
vg18d g18d 0 1.8 ac 0
vs18d s18d 0 0 ac 0
vb18d b18d 0 -0.9 ac 0
x18g d18g g18g s18g b18g sky130_fd_pr__rf_nfet_g5v0d10v5_bM04 ad=0.421 pd=3.29 as=0.63 ps=4.935 w=3.01 l=0.50 m=4 nrd=40.44 nrs=26.96
vd18g d18g 0 1.8 ac 0
vg18g g18g 0 1.8 ac 1
vs18g s18g 0 0 ac 0
vb18g b18g 0 -0.9 ac 0
x18s d18s g18s s18s b18s sky130_fd_pr__rf_nfet_g5v0d10v5_bM04 ad=0.421 pd=3.29 as=0.63 ps=4.935 w=3.01 l=0.50 m=4 nrd=40.44 nrs=26.96
vd18s d18s 0 1.8 ac 0
vg18s g18s 0 1.8 ac 0
vs18s s18s 0 0 ac 1
vb18s b18s 0 -0.9 ac 0
x18b d18b g18b s18b b18b sky130_fd_pr__rf_nfet_g5v0d10v5_bM04 ad=0.421 pd=3.29 as=0.63 ps=4.935 w=3.01 l=0.50 m=4 nrd=40.44 nrs=26.96
vd18b d18b 0 1.8 ac 0
vg18b g18b 0 1.8 ac 0
vs18b s18b 0 0 ac 0
vb18b b18b 0 -0.9 ac 1
* device x19 sky130_fd_pr__rf_nfet_g5v0d10v5_bM04 1.2 0.5 -0.001
x19d d19d g19d s19d b19d sky130_fd_pr__rf_nfet_g5v0d10v5_bM04 ad=0.421 pd=3.29 as=0.63 ps=4.935 w=3.01 l=0.50 m=4 nrd=40.44 nrs=26.96
vd19d d19d 0 1.2 ac 1
vg19d g19d 0 0.5 ac 0
vs19d s19d 0 0 ac 0
vb19d b19d 0 -0.001 ac 0
x19g d19g g19g s19g b19g sky130_fd_pr__rf_nfet_g5v0d10v5_bM04 ad=0.421 pd=3.29 as=0.63 ps=4.935 w=3.01 l=0.50 m=4 nrd=40.44 nrs=26.96
vd19g d19g 0 1.2 ac 0
vg19g g19g 0 0.5 ac 1
vs19g s19g 0 0 ac 0
vb19g b19g 0 -0.001 ac 0
x19s d19s g19s s19s b19s sky130_fd_pr__rf_nfet_g5v0d10v5_bM04 ad=0.421 pd=3.29 as=0.63 ps=4.935 w=3.01 l=0.50 m=4 nrd=40.44 nrs=26.96
vd19s d19s 0 1.2 ac 0
vg19s g19s 0 0.5 ac 0
vs19s s19s 0 0 ac 1
vb19s b19s 0 -0.001 ac 0
x19b d19b g19b s19b b19b sky130_fd_pr__rf_nfet_g5v0d10v5_bM04 ad=0.421 pd=3.29 as=0.63 ps=4.935 w=3.01 l=0.50 m=4 nrd=40.44 nrs=26.96
vd19b d19b 0 1.2 ac 0
vg19b g19b 0 0.5 ac 0
vs19b s19b 0 0 ac 0
vb19b b19b 0 -0.001 ac 1
* device x20 sky130_fd_pr__rf_nfet_g5v0d10v5_bM04 -0.6 1.2 -1
x20d d20d g20d s20d b20d sky130_fd_pr__rf_nfet_g5v0d10v5_bM04 ad=0.421 pd=3.29 as=0.63 ps=4.935 w=3.01 l=0.50 m=4 nrd=40.44 nrs=26.96
vd20d d20d 0 -0.6 ac 1
vg20d g20d 0 1.2 ac 0
vs20d s20d 0 0 ac 0
vb20d b20d 0 -1 ac 0
x20g d20g g20g s20g b20g sky130_fd_pr__rf_nfet_g5v0d10v5_bM04 ad=0.421 pd=3.29 as=0.63 ps=4.935 w=3.01 l=0.50 m=4 nrd=40.44 nrs=26.96
vd20g d20g 0 -0.6 ac 0
vg20g g20g 0 1.2 ac 1
vs20g s20g 0 0 ac 0
vb20g b20g 0 -1 ac 0
x20s d20s g20s s20s b20s sky130_fd_pr__rf_nfet_g5v0d10v5_bM04 ad=0.421 pd=3.29 as=0.63 ps=4.935 w=3.01 l=0.50 m=4 nrd=40.44 nrs=26.96
vd20s d20s 0 -0.6 ac 0
vg20s g20s 0 1.2 ac 0
vs20s s20s 0 0 ac 1
vb20s b20s 0 -1 ac 0
x20b d20b g20b s20b b20b sky130_fd_pr__rf_nfet_g5v0d10v5_bM04 ad=0.421 pd=3.29 as=0.63 ps=4.935 w=3.01 l=0.50 m=4 nrd=40.44 nrs=26.96
vd20b d20b 0 -0.6 ac 0
vg20b g20b 0 1.2 ac 0
vs20b s20b 0 0 ac 0
vb20b b20b 0 -1 ac 1
* device x21 sky130_fd_pr__rf_nfet_g5v0d10v5_bM04 -1.2 1.8 -1.5
x21d d21d g21d s21d b21d sky130_fd_pr__rf_nfet_g5v0d10v5_bM04 ad=0.421 pd=3.29 as=0.63 ps=4.935 w=3.01 l=0.50 m=4 nrd=40.44 nrs=26.96
vd21d d21d 0 -1.2 ac 1
vg21d g21d 0 1.8 ac 0
vs21d s21d 0 0 ac 0
vb21d b21d 0 -1.5 ac 0
x21g d21g g21g s21g b21g sky130_fd_pr__rf_nfet_g5v0d10v5_bM04 ad=0.421 pd=3.29 as=0.63 ps=4.935 w=3.01 l=0.50 m=4 nrd=40.44 nrs=26.96
vd21g d21g 0 -1.2 ac 0
vg21g g21g 0 1.8 ac 1
vs21g s21g 0 0 ac 0
vb21g b21g 0 -1.5 ac 0
x21s d21s g21s s21s b21s sky130_fd_pr__rf_nfet_g5v0d10v5_bM04 ad=0.421 pd=3.29 as=0.63 ps=4.935 w=3.01 l=0.50 m=4 nrd=40.44 nrs=26.96
vd21s d21s 0 -1.2 ac 0
vg21s g21s 0 1.8 ac 0
vs21s s21s 0 0 ac 1
vb21s b21s 0 -1.5 ac 0
x21b d21b g21b s21b b21b sky130_fd_pr__rf_nfet_g5v0d10v5_bM04 ad=0.421 pd=3.29 as=0.63 ps=4.935 w=3.01 l=0.50 m=4 nrd=40.44 nrs=26.96
vd21b d21b 0 -1.2 ac 0
vg21b g21b 0 1.8 ac 0
vs21b s21b 0 0 ac 0
vb21b b21b 0 -1.5 ac 1
* device x22 sky130_fd_pr__rf_nfet_01v8_lvt_bM04 0.05 1.2 -0.001
x22d d22d g22d s22d b22d sky130_fd_pr__rf_nfet_01v8_lvt_bM04 w=1.65 l=0.15 m=4
vd22d d22d 0 0.05 ac 1
vg22d g22d 0 1.2 ac 0
vs22d s22d 0 0 ac 0
vb22d b22d 0 -0.001 ac 0
x22g d22g g22g s22g b22g sky130_fd_pr__rf_nfet_01v8_lvt_bM04 w=1.65 l=0.15 m=4
vd22g d22g 0 0.05 ac 0
vg22g g22g 0 1.2 ac 1
vs22g s22g 0 0 ac 0
vb22g b22g 0 -0.001 ac 0
x22s d22s g22s s22s b22s sky130_fd_pr__rf_nfet_01v8_lvt_bM04 w=1.65 l=0.15 m=4
vd22s d22s 0 0.05 ac 0
vg22s g22s 0 1.2 ac 0
vs22s s22s 0 0 ac 1
vb22s b22s 0 -0.001 ac 0
x22b d22b g22b s22b b22b sky130_fd_pr__rf_nfet_01v8_lvt_bM04 w=1.65 l=0.15 m=4
vd22b d22b 0 0.05 ac 0
vg22b g22b 0 1.2 ac 0
vs22b s22b 0 0 ac 0
vb22b b22b 0 -0.001 ac 1
* device x23 sky130_fd_pr__rf_nfet_01v8_lvt_bM04 0.6 0.9 -0.5
x23d d23d g23d s23d b23d sky130_fd_pr__rf_nfet_01v8_lvt_bM04 w=1.65 l=0.15 m=4
vd23d d23d 0 0.6 ac 1
vg23d g23d 0 0.9 ac 0
vs23d s23d 0 0 ac 0
vb23d b23d 0 -0.5 ac 0
x23g d23g g23g s23g b23g sky130_fd_pr__rf_nfet_01v8_lvt_bM04 w=1.65 l=0.15 m=4
vd23g d23g 0 0.6 ac 0
vg23g g23g 0 0.9 ac 1
vs23g s23g 0 0 ac 0
vb23g b23g 0 -0.5 ac 0
x23s d23s g23s s23s b23s sky130_fd_pr__rf_nfet_01v8_lvt_bM04 w=1.65 l=0.15 m=4
vd23s d23s 0 0.6 ac 0
vg23s g23s 0 0.9 ac 0
vs23s s23s 0 0 ac 1
vb23s b23s 0 -0.5 ac 0
x23b d23b g23b s23b b23b sky130_fd_pr__rf_nfet_01v8_lvt_bM04 w=1.65 l=0.15 m=4
vd23b d23b 0 0.6 ac 0
vg23b g23b 0 0.9 ac 0
vs23b s23b 0 0 ac 0
vb23b b23b 0 -0.5 ac 1
* device x24 sky130_fd_pr__rf_nfet_01v8_lvt_bM04 1.8 1.2 -0.001
x24d d24d g24d s24d b24d sky130_fd_pr__rf_nfet_01v8_lvt_bM04 w=1.65 l=0.15 m=4
vd24d d24d 0 1.8 ac 1
vg24d g24d 0 1.2 ac 0
vs24d s24d 0 0 ac 0
vb24d b24d 0 -0.001 ac 0
x24g d24g g24g s24g b24g sky130_fd_pr__rf_nfet_01v8_lvt_bM04 w=1.65 l=0.15 m=4
vd24g d24g 0 1.8 ac 0
vg24g g24g 0 1.2 ac 1
vs24g s24g 0 0 ac 0
vb24g b24g 0 -0.001 ac 0
x24s d24s g24s s24s b24s sky130_fd_pr__rf_nfet_01v8_lvt_bM04 w=1.65 l=0.15 m=4
vd24s d24s 0 1.8 ac 0
vg24s g24s 0 1.2 ac 0
vs24s s24s 0 0 ac 1
vb24s b24s 0 -0.001 ac 0
x24b d24b g24b s24b b24b sky130_fd_pr__rf_nfet_01v8_lvt_bM04 w=1.65 l=0.15 m=4
vd24b d24b 0 1.8 ac 0
vg24b g24b 0 1.2 ac 0
vs24b s24b 0 0 ac 0
vb24b b24b 0 -0.001 ac 1
* device x25 sky130_fd_pr__rf_nfet_01v8_lvt_bM04 1.8 1.8 -0.9
x25d d25d g25d s25d b25d sky130_fd_pr__rf_nfet_01v8_lvt_bM04 w=1.65 l=0.15 m=4
vd25d d25d 0 1.8 ac 1
vg25d g25d 0 1.8 ac 0
vs25d s25d 0 0 ac 0
vb25d b25d 0 -0.9 ac 0
x25g d25g g25g s25g b25g sky130_fd_pr__rf_nfet_01v8_lvt_bM04 w=1.65 l=0.15 m=4
vd25g d25g 0 1.8 ac 0
vg25g g25g 0 1.8 ac 1
vs25g s25g 0 0 ac 0
vb25g b25g 0 -0.9 ac 0
x25s d25s g25s s25s b25s sky130_fd_pr__rf_nfet_01v8_lvt_bM04 w=1.65 l=0.15 m=4
vd25s d25s 0 1.8 ac 0
vg25s g25s 0 1.8 ac 0
vs25s s25s 0 0 ac 1
vb25s b25s 0 -0.9 ac 0
x25b d25b g25b s25b b25b sky130_fd_pr__rf_nfet_01v8_lvt_bM04 w=1.65 l=0.15 m=4
vd25b d25b 0 1.8 ac 0
vg25b g25b 0 1.8 ac 0
vs25b s25b 0 0 ac 0
vb25b b25b 0 -0.9 ac 1
* device x26 sky130_fd_pr__rf_nfet_01v8_lvt_bM04 1.2 0.5 -0.001
x26d d26d g26d s26d b26d sky130_fd_pr__rf_nfet_01v8_lvt_bM04 w=1.65 l=0.15 m=4
vd26d d26d 0 1.2 ac 1
vg26d g26d 0 0.5 ac 0
vs26d s26d 0 0 ac 0
vb26d b26d 0 -0.001 ac 0
x26g d26g g26g s26g b26g sky130_fd_pr__rf_nfet_01v8_lvt_bM04 w=1.65 l=0.15 m=4
vd26g d26g 0 1.2 ac 0
vg26g g26g 0 0.5 ac 1
vs26g s26g 0 0 ac 0
vb26g b26g 0 -0.001 ac 0
x26s d26s g26s s26s b26s sky130_fd_pr__rf_nfet_01v8_lvt_bM04 w=1.65 l=0.15 m=4
vd26s d26s 0 1.2 ac 0
vg26s g26s 0 0.5 ac 0
vs26s s26s 0 0 ac 1
vb26s b26s 0 -0.001 ac 0
x26b d26b g26b s26b b26b sky130_fd_pr__rf_nfet_01v8_lvt_bM04 w=1.65 l=0.15 m=4
vd26b d26b 0 1.2 ac 0
vg26b g26b 0 0.5 ac 0
vs26b s26b 0 0 ac 0
vb26b b26b 0 -0.001 ac 1
* device x27 sky130_fd_pr__rf_nfet_01v8_lvt_bM04 -0.6 1.2 -1
x27d d27d g27d s27d b27d sky130_fd_pr__rf_nfet_01v8_lvt_bM04 w=1.65 l=0.15 m=4
vd27d d27d 0 -0.6 ac 1
vg27d g27d 0 1.2 ac 0
vs27d s27d 0 0 ac 0
vb27d b27d 0 -1 ac 0
x27g d27g g27g s27g b27g sky130_fd_pr__rf_nfet_01v8_lvt_bM04 w=1.65 l=0.15 m=4
vd27g d27g 0 -0.6 ac 0
vg27g g27g 0 1.2 ac 1
vs27g s27g 0 0 ac 0
vb27g b27g 0 -1 ac 0
x27s d27s g27s s27s b27s sky130_fd_pr__rf_nfet_01v8_lvt_bM04 w=1.65 l=0.15 m=4
vd27s d27s 0 -0.6 ac 0
vg27s g27s 0 1.2 ac 0
vs27s s27s 0 0 ac 1
vb27s b27s 0 -1 ac 0
x27b d27b g27b s27b b27b sky130_fd_pr__rf_nfet_01v8_lvt_bM04 w=1.65 l=0.15 m=4
vd27b d27b 0 -0.6 ac 0
vg27b g27b 0 1.2 ac 0
vs27b s27b 0 0 ac 0
vb27b b27b 0 -1 ac 1
* device x28 sky130_fd_pr__rf_nfet_01v8_lvt_bM04 -1.2 1.8 -1.5
x28d d28d g28d s28d b28d sky130_fd_pr__rf_nfet_01v8_lvt_bM04 w=1.65 l=0.15 m=4
vd28d d28d 0 -1.2 ac 1
vg28d g28d 0 1.8 ac 0
vs28d s28d 0 0 ac 0
vb28d b28d 0 -1.5 ac 0
x28g d28g g28g s28g b28g sky130_fd_pr__rf_nfet_01v8_lvt_bM04 w=1.65 l=0.15 m=4
vd28g d28g 0 -1.2 ac 0
vg28g g28g 0 1.8 ac 1
vs28g s28g 0 0 ac 0
vb28g b28g 0 -1.5 ac 0
x28s d28s g28s s28s b28s sky130_fd_pr__rf_nfet_01v8_lvt_bM04 w=1.65 l=0.15 m=4
vd28s d28s 0 -1.2 ac 0
vg28s g28s 0 1.8 ac 0
vs28s s28s 0 0 ac 1
vb28s b28s 0 -1.5 ac 0
x28b d28b g28b s28b b28b sky130_fd_pr__rf_nfet_01v8_lvt_bM04 w=1.65 l=0.15 m=4
vd28b d28b 0 -1.2 ac 0
vg28b g28b 0 1.8 ac 0
vs28b s28b 0 0 ac 0
vb28b b28b 0 -1.5 ac 1
* device x29 sky130_fd_pr__rf_nfet_01v8_bM02 0.05 1.2 -0.001
x29d d29d g29d s29d b29d sky130_fd_pr__rf_nfet_01v8_bM02 ad=0.462 pd=3.86 as=0.693 ps=5.79 w=1.65 l=0.18 nf=2 m=1 nrd=36.40 nrs=24.27
vd29d d29d 0 0.05 ac 1
vg29d g29d 0 1.2 ac 0
vs29d s29d 0 0 ac 0
vb29d b29d 0 -0.001 ac 0
x29g d29g g29g s29g b29g sky130_fd_pr__rf_nfet_01v8_bM02 ad=0.462 pd=3.86 as=0.693 ps=5.79 w=1.65 l=0.18 nf=2 m=1 nrd=36.40 nrs=24.27
vd29g d29g 0 0.05 ac 0
vg29g g29g 0 1.2 ac 1
vs29g s29g 0 0 ac 0
vb29g b29g 0 -0.001 ac 0
x29s d29s g29s s29s b29s sky130_fd_pr__rf_nfet_01v8_bM02 ad=0.462 pd=3.86 as=0.693 ps=5.79 w=1.65 l=0.18 nf=2 m=1 nrd=36.40 nrs=24.27
vd29s d29s 0 0.05 ac 0
vg29s g29s 0 1.2 ac 0
vs29s s29s 0 0 ac 1
vb29s b29s 0 -0.001 ac 0
x29b d29b g29b s29b b29b sky130_fd_pr__rf_nfet_01v8_bM02 ad=0.462 pd=3.86 as=0.693 ps=5.79 w=1.65 l=0.18 nf=2 m=1 nrd=36.40 nrs=24.27
vd29b d29b 0 0.05 ac 0
vg29b g29b 0 1.2 ac 0
vs29b s29b 0 0 ac 0
vb29b b29b 0 -0.001 ac 1
* device x30 sky130_fd_pr__rf_nfet_01v8_bM02 0.6 0.9 -0.5
x30d d30d g30d s30d b30d sky130_fd_pr__rf_nfet_01v8_bM02 ad=0.462 pd=3.86 as=0.693 ps=5.79 w=1.65 l=0.18 nf=2 m=1 nrd=36.40 nrs=24.27
vd30d d30d 0 0.6 ac 1
vg30d g30d 0 0.9 ac 0
vs30d s30d 0 0 ac 0
vb30d b30d 0 -0.5 ac 0
x30g d30g g30g s30g b30g sky130_fd_pr__rf_nfet_01v8_bM02 ad=0.462 pd=3.86 as=0.693 ps=5.79 w=1.65 l=0.18 nf=2 m=1 nrd=36.40 nrs=24.27
vd30g d30g 0 0.6 ac 0
vg30g g30g 0 0.9 ac 1
vs30g s30g 0 0 ac 0
vb30g b30g 0 -0.5 ac 0
x30s d30s g30s s30s b30s sky130_fd_pr__rf_nfet_01v8_bM02 ad=0.462 pd=3.86 as=0.693 ps=5.79 w=1.65 l=0.18 nf=2 m=1 nrd=36.40 nrs=24.27
vd30s d30s 0 0.6 ac 0
vg30s g30s 0 0.9 ac 0
vs30s s30s 0 0 ac 1
vb30s b30s 0 -0.5 ac 0
x30b d30b g30b s30b b30b sky130_fd_pr__rf_nfet_01v8_bM02 ad=0.462 pd=3.86 as=0.693 ps=5.79 w=1.65 l=0.18 nf=2 m=1 nrd=36.40 nrs=24.27
vd30b d30b 0 0.6 ac 0
vg30b g30b 0 0.9 ac 0
vs30b s30b 0 0 ac 0
vb30b b30b 0 -0.5 ac 1
* device x31 sky130_fd_pr__rf_nfet_01v8_bM02 1.8 1.2 -0.001
x31d d31d g31d s31d b31d sky130_fd_pr__rf_nfet_01v8_bM02 ad=0.462 pd=3.86 as=0.693 ps=5.79 w=1.65 l=0.18 nf=2 m=1 nrd=36.40 nrs=24.27
vd31d d31d 0 1.8 ac 1
vg31d g31d 0 1.2 ac 0
vs31d s31d 0 0 ac 0
vb31d b31d 0 -0.001 ac 0
x31g d31g g31g s31g b31g sky130_fd_pr__rf_nfet_01v8_bM02 ad=0.462 pd=3.86 as=0.693 ps=5.79 w=1.65 l=0.18 nf=2 m=1 nrd=36.40 nrs=24.27
vd31g d31g 0 1.8 ac 0
vg31g g31g 0 1.2 ac 1
vs31g s31g 0 0 ac 0
vb31g b31g 0 -0.001 ac 0
x31s d31s g31s s31s b31s sky130_fd_pr__rf_nfet_01v8_bM02 ad=0.462 pd=3.86 as=0.693 ps=5.79 w=1.65 l=0.18 nf=2 m=1 nrd=36.40 nrs=24.27
vd31s d31s 0 1.8 ac 0
vg31s g31s 0 1.2 ac 0
vs31s s31s 0 0 ac 1
vb31s b31s 0 -0.001 ac 0
x31b d31b g31b s31b b31b sky130_fd_pr__rf_nfet_01v8_bM02 ad=0.462 pd=3.86 as=0.693 ps=5.79 w=1.65 l=0.18 nf=2 m=1 nrd=36.40 nrs=24.27
vd31b d31b 0 1.8 ac 0
vg31b g31b 0 1.2 ac 0
vs31b s31b 0 0 ac 0
vb31b b31b 0 -0.001 ac 1
* device x32 sky130_fd_pr__rf_nfet_01v8_bM02 1.8 1.8 -0.9
x32d d32d g32d s32d b32d sky130_fd_pr__rf_nfet_01v8_bM02 ad=0.462 pd=3.86 as=0.693 ps=5.79 w=1.65 l=0.18 nf=2 m=1 nrd=36.40 nrs=24.27
vd32d d32d 0 1.8 ac 1
vg32d g32d 0 1.8 ac 0
vs32d s32d 0 0 ac 0
vb32d b32d 0 -0.9 ac 0
x32g d32g g32g s32g b32g sky130_fd_pr__rf_nfet_01v8_bM02 ad=0.462 pd=3.86 as=0.693 ps=5.79 w=1.65 l=0.18 nf=2 m=1 nrd=36.40 nrs=24.27
vd32g d32g 0 1.8 ac 0
vg32g g32g 0 1.8 ac 1
vs32g s32g 0 0 ac 0
vb32g b32g 0 -0.9 ac 0
x32s d32s g32s s32s b32s sky130_fd_pr__rf_nfet_01v8_bM02 ad=0.462 pd=3.86 as=0.693 ps=5.79 w=1.65 l=0.18 nf=2 m=1 nrd=36.40 nrs=24.27
vd32s d32s 0 1.8 ac 0
vg32s g32s 0 1.8 ac 0
vs32s s32s 0 0 ac 1
vb32s b32s 0 -0.9 ac 0
x32b d32b g32b s32b b32b sky130_fd_pr__rf_nfet_01v8_bM02 ad=0.462 pd=3.86 as=0.693 ps=5.79 w=1.65 l=0.18 nf=2 m=1 nrd=36.40 nrs=24.27
vd32b d32b 0 1.8 ac 0
vg32b g32b 0 1.8 ac 0
vs32b s32b 0 0 ac 0
vb32b b32b 0 -0.9 ac 1
* device x33 sky130_fd_pr__rf_nfet_01v8_bM02 1.2 0.5 -0.001
x33d d33d g33d s33d b33d sky130_fd_pr__rf_nfet_01v8_bM02 ad=0.462 pd=3.86 as=0.693 ps=5.79 w=1.65 l=0.18 nf=2 m=1 nrd=36.40 nrs=24.27
vd33d d33d 0 1.2 ac 1
vg33d g33d 0 0.5 ac 0
vs33d s33d 0 0 ac 0
vb33d b33d 0 -0.001 ac 0
x33g d33g g33g s33g b33g sky130_fd_pr__rf_nfet_01v8_bM02 ad=0.462 pd=3.86 as=0.693 ps=5.79 w=1.65 l=0.18 nf=2 m=1 nrd=36.40 nrs=24.27
vd33g d33g 0 1.2 ac 0
vg33g g33g 0 0.5 ac 1
vs33g s33g 0 0 ac 0
vb33g b33g 0 -0.001 ac 0
x33s d33s g33s s33s b33s sky130_fd_pr__rf_nfet_01v8_bM02 ad=0.462 pd=3.86 as=0.693 ps=5.79 w=1.65 l=0.18 nf=2 m=1 nrd=36.40 nrs=24.27
vd33s d33s 0 1.2 ac 0
vg33s g33s 0 0.5 ac 0
vs33s s33s 0 0 ac 1
vb33s b33s 0 -0.001 ac 0
x33b d33b g33b s33b b33b sky130_fd_pr__rf_nfet_01v8_bM02 ad=0.462 pd=3.86 as=0.693 ps=5.79 w=1.65 l=0.18 nf=2 m=1 nrd=36.40 nrs=24.27
vd33b d33b 0 1.2 ac 0
vg33b g33b 0 0.5 ac 0
vs33b s33b 0 0 ac 0
vb33b b33b 0 -0.001 ac 1
* device x34 sky130_fd_pr__rf_nfet_01v8_bM02 -0.6 1.2 -1
x34d d34d g34d s34d b34d sky130_fd_pr__rf_nfet_01v8_bM02 ad=0.462 pd=3.86 as=0.693 ps=5.79 w=1.65 l=0.18 nf=2 m=1 nrd=36.40 nrs=24.27
vd34d d34d 0 -0.6 ac 1
vg34d g34d 0 1.2 ac 0
vs34d s34d 0 0 ac 0
vb34d b34d 0 -1 ac 0
x34g d34g g34g s34g b34g sky130_fd_pr__rf_nfet_01v8_bM02 ad=0.462 pd=3.86 as=0.693 ps=5.79 w=1.65 l=0.18 nf=2 m=1 nrd=36.40 nrs=24.27
vd34g d34g 0 -0.6 ac 0
vg34g g34g 0 1.2 ac 1
vs34g s34g 0 0 ac 0
vb34g b34g 0 -1 ac 0
x34s d34s g34s s34s b34s sky130_fd_pr__rf_nfet_01v8_bM02 ad=0.462 pd=3.86 as=0.693 ps=5.79 w=1.65 l=0.18 nf=2 m=1 nrd=36.40 nrs=24.27
vd34s d34s 0 -0.6 ac 0
vg34s g34s 0 1.2 ac 0
vs34s s34s 0 0 ac 1
vb34s b34s 0 -1 ac 0
x34b d34b g34b s34b b34b sky130_fd_pr__rf_nfet_01v8_bM02 ad=0.462 pd=3.86 as=0.693 ps=5.79 w=1.65 l=0.18 nf=2 m=1 nrd=36.40 nrs=24.27
vd34b d34b 0 -0.6 ac 0
vg34b g34b 0 1.2 ac 0
vs34b s34b 0 0 ac 0
vb34b b34b 0 -1 ac 1
* device x35 sky130_fd_pr__rf_nfet_01v8_bM02 -1.2 1.8 -1.5
x35d d35d g35d s35d b35d sky130_fd_pr__rf_nfet_01v8_bM02 ad=0.462 pd=3.86 as=0.693 ps=5.79 w=1.65 l=0.18 nf=2 m=1 nrd=36.40 nrs=24.27
vd35d d35d 0 -1.2 ac 1
vg35d g35d 0 1.8 ac 0
vs35d s35d 0 0 ac 0
vb35d b35d 0 -1.5 ac 0
x35g d35g g35g s35g b35g sky130_fd_pr__rf_nfet_01v8_bM02 ad=0.462 pd=3.86 as=0.693 ps=5.79 w=1.65 l=0.18 nf=2 m=1 nrd=36.40 nrs=24.27
vd35g d35g 0 -1.2 ac 0
vg35g g35g 0 1.8 ac 1
vs35g s35g 0 0 ac 0
vb35g b35g 0 -1.5 ac 0
x35s d35s g35s s35s b35s sky130_fd_pr__rf_nfet_01v8_bM02 ad=0.462 pd=3.86 as=0.693 ps=5.79 w=1.65 l=0.18 nf=2 m=1 nrd=36.40 nrs=24.27
vd35s d35s 0 -1.2 ac 0
vg35s g35s 0 1.8 ac 0
vs35s s35s 0 0 ac 1
vb35s b35s 0 -1.5 ac 0
x35b d35b g35b s35b b35b sky130_fd_pr__rf_nfet_01v8_bM02 ad=0.462 pd=3.86 as=0.693 ps=5.79 w=1.65 l=0.18 nf=2 m=1 nrd=36.40 nrs=24.27
vd35b d35b 0 -1.2 ac 0
vg35b g35b 0 1.8 ac 0
vs35b s35b 0 0 ac 0
vb35b b35b 0 -1.5 ac 1
* device x36 sky130_fd_pr__rf_nfet_01v8_bM04 0.05 1.2 -0.001
x36d d36d g36d s36d b36d sky130_fd_pr__rf_nfet_01v8_bM04 ad=0.231 pd=1.93 as=0.347 ps=2.90 w=1.65 l=0.15 m=4 nrd=72.80 nrs=48.53
vd36d d36d 0 0.05 ac 1
vg36d g36d 0 1.2 ac 0
vs36d s36d 0 0 ac 0
vb36d b36d 0 -0.001 ac 0
x36g d36g g36g s36g b36g sky130_fd_pr__rf_nfet_01v8_bM04 ad=0.231 pd=1.93 as=0.347 ps=2.90 w=1.65 l=0.15 m=4 nrd=72.80 nrs=48.53
vd36g d36g 0 0.05 ac 0
vg36g g36g 0 1.2 ac 1
vs36g s36g 0 0 ac 0
vb36g b36g 0 -0.001 ac 0
x36s d36s g36s s36s b36s sky130_fd_pr__rf_nfet_01v8_bM04 ad=0.231 pd=1.93 as=0.347 ps=2.90 w=1.65 l=0.15 m=4 nrd=72.80 nrs=48.53
vd36s d36s 0 0.05 ac 0
vg36s g36s 0 1.2 ac 0
vs36s s36s 0 0 ac 1
vb36s b36s 0 -0.001 ac 0
x36b d36b g36b s36b b36b sky130_fd_pr__rf_nfet_01v8_bM04 ad=0.231 pd=1.93 as=0.347 ps=2.90 w=1.65 l=0.15 m=4 nrd=72.80 nrs=48.53
vd36b d36b 0 0.05 ac 0
vg36b g36b 0 1.2 ac 0
vs36b s36b 0 0 ac 0
vb36b b36b 0 -0.001 ac 1
* device x37 sky130_fd_pr__rf_nfet_01v8_bM04 0.6 0.9 -0.5
x37d d37d g37d s37d b37d sky130_fd_pr__rf_nfet_01v8_bM04 ad=0.231 pd=1.93 as=0.347 ps=2.90 w=1.65 l=0.15 m=4 nrd=72.80 nrs=48.53
vd37d d37d 0 0.6 ac 1
vg37d g37d 0 0.9 ac 0
vs37d s37d 0 0 ac 0
vb37d b37d 0 -0.5 ac 0
x37g d37g g37g s37g b37g sky130_fd_pr__rf_nfet_01v8_bM04 ad=0.231 pd=1.93 as=0.347 ps=2.90 w=1.65 l=0.15 m=4 nrd=72.80 nrs=48.53
vd37g d37g 0 0.6 ac 0
vg37g g37g 0 0.9 ac 1
vs37g s37g 0 0 ac 0
vb37g b37g 0 -0.5 ac 0
x37s d37s g37s s37s b37s sky130_fd_pr__rf_nfet_01v8_bM04 ad=0.231 pd=1.93 as=0.347 ps=2.90 w=1.65 l=0.15 m=4 nrd=72.80 nrs=48.53
vd37s d37s 0 0.6 ac 0
vg37s g37s 0 0.9 ac 0
vs37s s37s 0 0 ac 1
vb37s b37s 0 -0.5 ac 0
x37b d37b g37b s37b b37b sky130_fd_pr__rf_nfet_01v8_bM04 ad=0.231 pd=1.93 as=0.347 ps=2.90 w=1.65 l=0.15 m=4 nrd=72.80 nrs=48.53
vd37b d37b 0 0.6 ac 0
vg37b g37b 0 0.9 ac 0
vs37b s37b 0 0 ac 0
vb37b b37b 0 -0.5 ac 1
* device x38 sky130_fd_pr__rf_nfet_01v8_bM04 1.8 1.2 -0.001
x38d d38d g38d s38d b38d sky130_fd_pr__rf_nfet_01v8_bM04 ad=0.231 pd=1.93 as=0.347 ps=2.90 w=1.65 l=0.15 m=4 nrd=72.80 nrs=48.53
vd38d d38d 0 1.8 ac 1
vg38d g38d 0 1.2 ac 0
vs38d s38d 0 0 ac 0
vb38d b38d 0 -0.001 ac 0
x38g d38g g38g s38g b38g sky130_fd_pr__rf_nfet_01v8_bM04 ad=0.231 pd=1.93 as=0.347 ps=2.90 w=1.65 l=0.15 m=4 nrd=72.80 nrs=48.53
vd38g d38g 0 1.8 ac 0
vg38g g38g 0 1.2 ac 1
vs38g s38g 0 0 ac 0
vb38g b38g 0 -0.001 ac 0
x38s d38s g38s s38s b38s sky130_fd_pr__rf_nfet_01v8_bM04 ad=0.231 pd=1.93 as=0.347 ps=2.90 w=1.65 l=0.15 m=4 nrd=72.80 nrs=48.53
vd38s d38s 0 1.8 ac 0
vg38s g38s 0 1.2 ac 0
vs38s s38s 0 0 ac 1
vb38s b38s 0 -0.001 ac 0
x38b d38b g38b s38b b38b sky130_fd_pr__rf_nfet_01v8_bM04 ad=0.231 pd=1.93 as=0.347 ps=2.90 w=1.65 l=0.15 m=4 nrd=72.80 nrs=48.53
vd38b d38b 0 1.8 ac 0
vg38b g38b 0 1.2 ac 0
vs38b s38b 0 0 ac 0
vb38b b38b 0 -0.001 ac 1
* device x39 sky130_fd_pr__rf_nfet_01v8_bM04 1.8 1.8 -0.9
x39d d39d g39d s39d b39d sky130_fd_pr__rf_nfet_01v8_bM04 ad=0.231 pd=1.93 as=0.347 ps=2.90 w=1.65 l=0.15 m=4 nrd=72.80 nrs=48.53
vd39d d39d 0 1.8 ac 1
vg39d g39d 0 1.8 ac 0
vs39d s39d 0 0 ac 0
vb39d b39d 0 -0.9 ac 0
x39g d39g g39g s39g b39g sky130_fd_pr__rf_nfet_01v8_bM04 ad=0.231 pd=1.93 as=0.347 ps=2.90 w=1.65 l=0.15 m=4 nrd=72.80 nrs=48.53
vd39g d39g 0 1.8 ac 0
vg39g g39g 0 1.8 ac 1
vs39g s39g 0 0 ac 0
vb39g b39g 0 -0.9 ac 0
x39s d39s g39s s39s b39s sky130_fd_pr__rf_nfet_01v8_bM04 ad=0.231 pd=1.93 as=0.347 ps=2.90 w=1.65 l=0.15 m=4 nrd=72.80 nrs=48.53
vd39s d39s 0 1.8 ac 0
vg39s g39s 0 1.8 ac 0
vs39s s39s 0 0 ac 1
vb39s b39s 0 -0.9 ac 0
x39b d39b g39b s39b b39b sky130_fd_pr__rf_nfet_01v8_bM04 ad=0.231 pd=1.93 as=0.347 ps=2.90 w=1.65 l=0.15 m=4 nrd=72.80 nrs=48.53
vd39b d39b 0 1.8 ac 0
vg39b g39b 0 1.8 ac 0
vs39b s39b 0 0 ac 0
vb39b b39b 0 -0.9 ac 1
* device x40 sky130_fd_pr__rf_nfet_01v8_bM04 1.2 0.5 -0.001
x40d d40d g40d s40d b40d sky130_fd_pr__rf_nfet_01v8_bM04 ad=0.231 pd=1.93 as=0.347 ps=2.90 w=1.65 l=0.15 m=4 nrd=72.80 nrs=48.53
vd40d d40d 0 1.2 ac 1
vg40d g40d 0 0.5 ac 0
vs40d s40d 0 0 ac 0
vb40d b40d 0 -0.001 ac 0
x40g d40g g40g s40g b40g sky130_fd_pr__rf_nfet_01v8_bM04 ad=0.231 pd=1.93 as=0.347 ps=2.90 w=1.65 l=0.15 m=4 nrd=72.80 nrs=48.53
vd40g d40g 0 1.2 ac 0
vg40g g40g 0 0.5 ac 1
vs40g s40g 0 0 ac 0
vb40g b40g 0 -0.001 ac 0
x40s d40s g40s s40s b40s sky130_fd_pr__rf_nfet_01v8_bM04 ad=0.231 pd=1.93 as=0.347 ps=2.90 w=1.65 l=0.15 m=4 nrd=72.80 nrs=48.53
vd40s d40s 0 1.2 ac 0
vg40s g40s 0 0.5 ac 0
vs40s s40s 0 0 ac 1
vb40s b40s 0 -0.001 ac 0
x40b d40b g40b s40b b40b sky130_fd_pr__rf_nfet_01v8_bM04 ad=0.231 pd=1.93 as=0.347 ps=2.90 w=1.65 l=0.15 m=4 nrd=72.80 nrs=48.53
vd40b d40b 0 1.2 ac 0
vg40b g40b 0 0.5 ac 0
vs40b s40b 0 0 ac 0
vb40b b40b 0 -0.001 ac 1
* device x41 sky130_fd_pr__rf_nfet_01v8_bM04 -0.6 1.2 -1
x41d d41d g41d s41d b41d sky130_fd_pr__rf_nfet_01v8_bM04 ad=0.231 pd=1.93 as=0.347 ps=2.90 w=1.65 l=0.15 m=4 nrd=72.80 nrs=48.53
vd41d d41d 0 -0.6 ac 1
vg41d g41d 0 1.2 ac 0
vs41d s41d 0 0 ac 0
vb41d b41d 0 -1 ac 0
x41g d41g g41g s41g b41g sky130_fd_pr__rf_nfet_01v8_bM04 ad=0.231 pd=1.93 as=0.347 ps=2.90 w=1.65 l=0.15 m=4 nrd=72.80 nrs=48.53
vd41g d41g 0 -0.6 ac 0
vg41g g41g 0 1.2 ac 1
vs41g s41g 0 0 ac 0
vb41g b41g 0 -1 ac 0
x41s d41s g41s s41s b41s sky130_fd_pr__rf_nfet_01v8_bM04 ad=0.231 pd=1.93 as=0.347 ps=2.90 w=1.65 l=0.15 m=4 nrd=72.80 nrs=48.53
vd41s d41s 0 -0.6 ac 0
vg41s g41s 0 1.2 ac 0
vs41s s41s 0 0 ac 1
vb41s b41s 0 -1 ac 0
x41b d41b g41b s41b b41b sky130_fd_pr__rf_nfet_01v8_bM04 ad=0.231 pd=1.93 as=0.347 ps=2.90 w=1.65 l=0.15 m=4 nrd=72.80 nrs=48.53
vd41b d41b 0 -0.6 ac 0
vg41b g41b 0 1.2 ac 0
vs41b s41b 0 0 ac 0
vb41b b41b 0 -1 ac 1
* device x42 sky130_fd_pr__rf_nfet_01v8_bM04 -1.2 1.8 -1.5
x42d d42d g42d s42d b42d sky130_fd_pr__rf_nfet_01v8_bM04 ad=0.231 pd=1.93 as=0.347 ps=2.90 w=1.65 l=0.15 m=4 nrd=72.80 nrs=48.53
vd42d d42d 0 -1.2 ac 1
vg42d g42d 0 1.8 ac 0
vs42d s42d 0 0 ac 0
vb42d b42d 0 -1.5 ac 0
x42g d42g g42g s42g b42g sky130_fd_pr__rf_nfet_01v8_bM04 ad=0.231 pd=1.93 as=0.347 ps=2.90 w=1.65 l=0.15 m=4 nrd=72.80 nrs=48.53
vd42g d42g 0 -1.2 ac 0
vg42g g42g 0 1.8 ac 1
vs42g s42g 0 0 ac 0
vb42g b42g 0 -1.5 ac 0
x42s d42s g42s s42s b42s sky130_fd_pr__rf_nfet_01v8_bM04 ad=0.231 pd=1.93 as=0.347 ps=2.90 w=1.65 l=0.15 m=4 nrd=72.80 nrs=48.53
vd42s d42s 0 -1.2 ac 0
vg42s g42s 0 1.8 ac 0
vs42s s42s 0 0 ac 1
vb42s b42s 0 -1.5 ac 0
x42b d42b g42b s42b b42b sky130_fd_pr__rf_nfet_01v8_bM04 ad=0.231 pd=1.93 as=0.347 ps=2.90 w=1.65 l=0.15 m=4 nrd=72.80 nrs=48.53
vd42b d42b 0 -1.2 ac 0
vg42b g42b 0 1.8 ac 0
vs42b s42b 0 0 ac 0
vb42b b42b 0 -1.5 ac 1
* device x43 sky130_fd_pr__rf_pfet_01v8_bM04 -0.05 -1.2 0.001
x43d d43d g43d s43d b43d sky130_fd_pr__rf_pfet_01v8_bM04 ad=0.231 pd=1.93 as=0.347 ps=2.90 w=1.65 l=0.15 m=4 nrd=240.00 nrs=160.00
vd43d d43d 0 -0.05 ac 1
vg43d g43d 0 -1.2 ac 0
vs43d s43d 0 0 ac 0
vb43d b43d 0 0.001 ac 0
x43g d43g g43g s43g b43g sky130_fd_pr__rf_pfet_01v8_bM04 ad=0.231 pd=1.93 as=0.347 ps=2.90 w=1.65 l=0.15 m=4 nrd=240.00 nrs=160.00
vd43g d43g 0 -0.05 ac 0
vg43g g43g 0 -1.2 ac 1
vs43g s43g 0 0 ac 0
vb43g b43g 0 0.001 ac 0
x43s d43s g43s s43s b43s sky130_fd_pr__rf_pfet_01v8_bM04 ad=0.231 pd=1.93 as=0.347 ps=2.90 w=1.65 l=0.15 m=4 nrd=240.00 nrs=160.00
vd43s d43s 0 -0.05 ac 0
vg43s g43s 0 -1.2 ac 0
vs43s s43s 0 0 ac 1
vb43s b43s 0 0.001 ac 0
x43b d43b g43b s43b b43b sky130_fd_pr__rf_pfet_01v8_bM04 ad=0.231 pd=1.93 as=0.347 ps=2.90 w=1.65 l=0.15 m=4 nrd=240.00 nrs=160.00
vd43b d43b 0 -0.05 ac 0
vg43b g43b 0 -1.2 ac 0
vs43b s43b 0 0 ac 0
vb43b b43b 0 0.001 ac 1
* device x44 sky130_fd_pr__rf_pfet_01v8_bM04 -0.6 -0.9 0.5
x44d d44d g44d s44d b44d sky130_fd_pr__rf_pfet_01v8_bM04 ad=0.231 pd=1.93 as=0.347 ps=2.90 w=1.65 l=0.15 m=4 nrd=240.00 nrs=160.00
vd44d d44d 0 -0.6 ac 1
vg44d g44d 0 -0.9 ac 0
vs44d s44d 0 0 ac 0
vb44d b44d 0 0.5 ac 0
x44g d44g g44g s44g b44g sky130_fd_pr__rf_pfet_01v8_bM04 ad=0.231 pd=1.93 as=0.347 ps=2.90 w=1.65 l=0.15 m=4 nrd=240.00 nrs=160.00
vd44g d44g 0 -0.6 ac 0
vg44g g44g 0 -0.9 ac 1
vs44g s44g 0 0 ac 0
vb44g b44g 0 0.5 ac 0
x44s d44s g44s s44s b44s sky130_fd_pr__rf_pfet_01v8_bM04 ad=0.231 pd=1.93 as=0.347 ps=2.90 w=1.65 l=0.15 m=4 nrd=240.00 nrs=160.00
vd44s d44s 0 -0.6 ac 0
vg44s g44s 0 -0.9 ac 0
vs44s s44s 0 0 ac 1
vb44s b44s 0 0.5 ac 0
x44b d44b g44b s44b b44b sky130_fd_pr__rf_pfet_01v8_bM04 ad=0.231 pd=1.93 as=0.347 ps=2.90 w=1.65 l=0.15 m=4 nrd=240.00 nrs=160.00
vd44b d44b 0 -0.6 ac 0
vg44b g44b 0 -0.9 ac 0
vs44b s44b 0 0 ac 0
vb44b b44b 0 0.5 ac 1
* device x45 sky130_fd_pr__rf_pfet_01v8_bM04 -1.8 -1.2 0.001
x45d d45d g45d s45d b45d sky130_fd_pr__rf_pfet_01v8_bM04 ad=0.231 pd=1.93 as=0.347 ps=2.90 w=1.65 l=0.15 m=4 nrd=240.00 nrs=160.00
vd45d d45d 0 -1.8 ac 1
vg45d g45d 0 -1.2 ac 0
vs45d s45d 0 0 ac 0
vb45d b45d 0 0.001 ac 0
x45g d45g g45g s45g b45g sky130_fd_pr__rf_pfet_01v8_bM04 ad=0.231 pd=1.93 as=0.347 ps=2.90 w=1.65 l=0.15 m=4 nrd=240.00 nrs=160.00
vd45g d45g 0 -1.8 ac 0
vg45g g45g 0 -1.2 ac 1
vs45g s45g 0 0 ac 0
vb45g b45g 0 0.001 ac 0
x45s d45s g45s s45s b45s sky130_fd_pr__rf_pfet_01v8_bM04 ad=0.231 pd=1.93 as=0.347 ps=2.90 w=1.65 l=0.15 m=4 nrd=240.00 nrs=160.00
vd45s d45s 0 -1.8 ac 0
vg45s g45s 0 -1.2 ac 0
vs45s s45s 0 0 ac 1
vb45s b45s 0 0.001 ac 0
x45b d45b g45b s45b b45b sky130_fd_pr__rf_pfet_01v8_bM04 ad=0.231 pd=1.93 as=0.347 ps=2.90 w=1.65 l=0.15 m=4 nrd=240.00 nrs=160.00
vd45b d45b 0 -1.8 ac 0
vg45b g45b 0 -1.2 ac 0
vs45b s45b 0 0 ac 0
vb45b b45b 0 0.001 ac 1
* device x46 sky130_fd_pr__rf_pfet_01v8_bM04 -1.8 -1.8 0.9
x46d d46d g46d s46d b46d sky130_fd_pr__rf_pfet_01v8_bM04 ad=0.231 pd=1.93 as=0.347 ps=2.90 w=1.65 l=0.15 m=4 nrd=240.00 nrs=160.00
vd46d d46d 0 -1.8 ac 1
vg46d g46d 0 -1.8 ac 0
vs46d s46d 0 0 ac 0
vb46d b46d 0 0.9 ac 0
x46g d46g g46g s46g b46g sky130_fd_pr__rf_pfet_01v8_bM04 ad=0.231 pd=1.93 as=0.347 ps=2.90 w=1.65 l=0.15 m=4 nrd=240.00 nrs=160.00
vd46g d46g 0 -1.8 ac 0
vg46g g46g 0 -1.8 ac 1
vs46g s46g 0 0 ac 0
vb46g b46g 0 0.9 ac 0
x46s d46s g46s s46s b46s sky130_fd_pr__rf_pfet_01v8_bM04 ad=0.231 pd=1.93 as=0.347 ps=2.90 w=1.65 l=0.15 m=4 nrd=240.00 nrs=160.00
vd46s d46s 0 -1.8 ac 0
vg46s g46s 0 -1.8 ac 0
vs46s s46s 0 0 ac 1
vb46s b46s 0 0.9 ac 0
x46b d46b g46b s46b b46b sky130_fd_pr__rf_pfet_01v8_bM04 ad=0.231 pd=1.93 as=0.347 ps=2.90 w=1.65 l=0.15 m=4 nrd=240.00 nrs=160.00
vd46b d46b 0 -1.8 ac 0
vg46b g46b 0 -1.8 ac 0
vs46b s46b 0 0 ac 0
vb46b b46b 0 0.9 ac 1
* device x47 sky130_fd_pr__rf_pfet_01v8_bM04 -1.2 -0.5 0.001
x47d d47d g47d s47d b47d sky130_fd_pr__rf_pfet_01v8_bM04 ad=0.231 pd=1.93 as=0.347 ps=2.90 w=1.65 l=0.15 m=4 nrd=240.00 nrs=160.00
vd47d d47d 0 -1.2 ac 1
vg47d g47d 0 -0.5 ac 0
vs47d s47d 0 0 ac 0
vb47d b47d 0 0.001 ac 0
x47g d47g g47g s47g b47g sky130_fd_pr__rf_pfet_01v8_bM04 ad=0.231 pd=1.93 as=0.347 ps=2.90 w=1.65 l=0.15 m=4 nrd=240.00 nrs=160.00
vd47g d47g 0 -1.2 ac 0
vg47g g47g 0 -0.5 ac 1
vs47g s47g 0 0 ac 0
vb47g b47g 0 0.001 ac 0
x47s d47s g47s s47s b47s sky130_fd_pr__rf_pfet_01v8_bM04 ad=0.231 pd=1.93 as=0.347 ps=2.90 w=1.65 l=0.15 m=4 nrd=240.00 nrs=160.00
vd47s d47s 0 -1.2 ac 0
vg47s g47s 0 -0.5 ac 0
vs47s s47s 0 0 ac 1
vb47s b47s 0 0.001 ac 0
x47b d47b g47b s47b b47b sky130_fd_pr__rf_pfet_01v8_bM04 ad=0.231 pd=1.93 as=0.347 ps=2.90 w=1.65 l=0.15 m=4 nrd=240.00 nrs=160.00
vd47b d47b 0 -1.2 ac 0
vg47b g47b 0 -0.5 ac 0
vs47b s47b 0 0 ac 0
vb47b b47b 0 0.001 ac 1
* device x48 sky130_fd_pr__rf_pfet_01v8_bM04 0.6 -1.2 1
x48d d48d g48d s48d b48d sky130_fd_pr__rf_pfet_01v8_bM04 ad=0.231 pd=1.93 as=0.347 ps=2.90 w=1.65 l=0.15 m=4 nrd=240.00 nrs=160.00
vd48d d48d 0 0.6 ac 1
vg48d g48d 0 -1.2 ac 0
vs48d s48d 0 0 ac 0
vb48d b48d 0 1 ac 0
x48g d48g g48g s48g b48g sky130_fd_pr__rf_pfet_01v8_bM04 ad=0.231 pd=1.93 as=0.347 ps=2.90 w=1.65 l=0.15 m=4 nrd=240.00 nrs=160.00
vd48g d48g 0 0.6 ac 0
vg48g g48g 0 -1.2 ac 1
vs48g s48g 0 0 ac 0
vb48g b48g 0 1 ac 0
x48s d48s g48s s48s b48s sky130_fd_pr__rf_pfet_01v8_bM04 ad=0.231 pd=1.93 as=0.347 ps=2.90 w=1.65 l=0.15 m=4 nrd=240.00 nrs=160.00
vd48s d48s 0 0.6 ac 0
vg48s g48s 0 -1.2 ac 0
vs48s s48s 0 0 ac 1
vb48s b48s 0 1 ac 0
x48b d48b g48b s48b b48b sky130_fd_pr__rf_pfet_01v8_bM04 ad=0.231 pd=1.93 as=0.347 ps=2.90 w=1.65 l=0.15 m=4 nrd=240.00 nrs=160.00
vd48b d48b 0 0.6 ac 0
vg48b g48b 0 -1.2 ac 0
vs48b s48b 0 0 ac 0
vb48b b48b 0 1 ac 1
* device x49 sky130_fd_pr__rf_pfet_01v8_bM04 1.2 -1.8 1.5
x49d d49d g49d s49d b49d sky130_fd_pr__rf_pfet_01v8_bM04 ad=0.231 pd=1.93 as=0.347 ps=2.90 w=1.65 l=0.15 m=4 nrd=240.00 nrs=160.00
vd49d d49d 0 1.2 ac 1
vg49d g49d 0 -1.8 ac 0
vs49d s49d 0 0 ac 0
vb49d b49d 0 1.5 ac 0
x49g d49g g49g s49g b49g sky130_fd_pr__rf_pfet_01v8_bM04 ad=0.231 pd=1.93 as=0.347 ps=2.90 w=1.65 l=0.15 m=4 nrd=240.00 nrs=160.00
vd49g d49g 0 1.2 ac 0
vg49g g49g 0 -1.8 ac 1
vs49g s49g 0 0 ac 0
vb49g b49g 0 1.5 ac 0
x49s d49s g49s s49s b49s sky130_fd_pr__rf_pfet_01v8_bM04 ad=0.231 pd=1.93 as=0.347 ps=2.90 w=1.65 l=0.15 m=4 nrd=240.00 nrs=160.00
vd49s d49s 0 1.2 ac 0
vg49s g49s 0 -1.8 ac 0
vs49s s49s 0 0 ac 1
vb49s b49s 0 1.5 ac 0
x49b d49b g49b s49b b49b sky130_fd_pr__rf_pfet_01v8_bM04 ad=0.231 pd=1.93 as=0.347 ps=2.90 w=1.65 l=0.15 m=4 nrd=240.00 nrs=160.00
vd49b d49b 0 1.2 ac 0
vg49b g49b 0 -1.8 ac 0
vs49b s49b 0 0 ac 0
vb49b b49b 0 1.5 ac 1
* device x50 sky130_fd_pr__rf_nfet_g5v0d10v5_bM02 0.05 1.2 -0.001
x50d d50d g50d s50d b50d sky130_fd_pr__rf_nfet_g5v0d10v5_bM02 ad=0.42 pd=3.29 as=0.84 ps=6.58 w=3.01 l=0.50 m=2 nrd=40.44 nrs=20.22
vd50d d50d 0 0.05 ac 1
vg50d g50d 0 1.2 ac 0
vs50d s50d 0 0 ac 0
vb50d b50d 0 -0.001 ac 0
x50g d50g g50g s50g b50g sky130_fd_pr__rf_nfet_g5v0d10v5_bM02 ad=0.42 pd=3.29 as=0.84 ps=6.58 w=3.01 l=0.50 m=2 nrd=40.44 nrs=20.22
vd50g d50g 0 0.05 ac 0
vg50g g50g 0 1.2 ac 1
vs50g s50g 0 0 ac 0
vb50g b50g 0 -0.001 ac 0
x50s d50s g50s s50s b50s sky130_fd_pr__rf_nfet_g5v0d10v5_bM02 ad=0.42 pd=3.29 as=0.84 ps=6.58 w=3.01 l=0.50 m=2 nrd=40.44 nrs=20.22
vd50s d50s 0 0.05 ac 0
vg50s g50s 0 1.2 ac 0
vs50s s50s 0 0 ac 1
vb50s b50s 0 -0.001 ac 0
x50b d50b g50b s50b b50b sky130_fd_pr__rf_nfet_g5v0d10v5_bM02 ad=0.42 pd=3.29 as=0.84 ps=6.58 w=3.01 l=0.50 m=2 nrd=40.44 nrs=20.22
vd50b d50b 0 0.05 ac 0
vg50b g50b 0 1.2 ac 0
vs50b s50b 0 0 ac 0
vb50b b50b 0 -0.001 ac 1
* device x51 sky130_fd_pr__rf_nfet_g5v0d10v5_bM02 0.6 0.9 -0.5
x51d d51d g51d s51d b51d sky130_fd_pr__rf_nfet_g5v0d10v5_bM02 ad=0.42 pd=3.29 as=0.84 ps=6.58 w=3.01 l=0.50 m=2 nrd=40.44 nrs=20.22
vd51d d51d 0 0.6 ac 1
vg51d g51d 0 0.9 ac 0
vs51d s51d 0 0 ac 0
vb51d b51d 0 -0.5 ac 0
x51g d51g g51g s51g b51g sky130_fd_pr__rf_nfet_g5v0d10v5_bM02 ad=0.42 pd=3.29 as=0.84 ps=6.58 w=3.01 l=0.50 m=2 nrd=40.44 nrs=20.22
vd51g d51g 0 0.6 ac 0
vg51g g51g 0 0.9 ac 1
vs51g s51g 0 0 ac 0
vb51g b51g 0 -0.5 ac 0
x51s d51s g51s s51s b51s sky130_fd_pr__rf_nfet_g5v0d10v5_bM02 ad=0.42 pd=3.29 as=0.84 ps=6.58 w=3.01 l=0.50 m=2 nrd=40.44 nrs=20.22
vd51s d51s 0 0.6 ac 0
vg51s g51s 0 0.9 ac 0
vs51s s51s 0 0 ac 1
vb51s b51s 0 -0.5 ac 0
x51b d51b g51b s51b b51b sky130_fd_pr__rf_nfet_g5v0d10v5_bM02 ad=0.42 pd=3.29 as=0.84 ps=6.58 w=3.01 l=0.50 m=2 nrd=40.44 nrs=20.22
vd51b d51b 0 0.6 ac 0
vg51b g51b 0 0.9 ac 0
vs51b s51b 0 0 ac 0
vb51b b51b 0 -0.5 ac 1
* device x52 sky130_fd_pr__rf_nfet_g5v0d10v5_bM02 1.8 1.2 -0.001
x52d d52d g52d s52d b52d sky130_fd_pr__rf_nfet_g5v0d10v5_bM02 ad=0.42 pd=3.29 as=0.84 ps=6.58 w=3.01 l=0.50 m=2 nrd=40.44 nrs=20.22
vd52d d52d 0 1.8 ac 1
vg52d g52d 0 1.2 ac 0
vs52d s52d 0 0 ac 0
vb52d b52d 0 -0.001 ac 0
x52g d52g g52g s52g b52g sky130_fd_pr__rf_nfet_g5v0d10v5_bM02 ad=0.42 pd=3.29 as=0.84 ps=6.58 w=3.01 l=0.50 m=2 nrd=40.44 nrs=20.22
vd52g d52g 0 1.8 ac 0
vg52g g52g 0 1.2 ac 1
vs52g s52g 0 0 ac 0
vb52g b52g 0 -0.001 ac 0
x52s d52s g52s s52s b52s sky130_fd_pr__rf_nfet_g5v0d10v5_bM02 ad=0.42 pd=3.29 as=0.84 ps=6.58 w=3.01 l=0.50 m=2 nrd=40.44 nrs=20.22
vd52s d52s 0 1.8 ac 0
vg52s g52s 0 1.2 ac 0
vs52s s52s 0 0 ac 1
vb52s b52s 0 -0.001 ac 0
x52b d52b g52b s52b b52b sky130_fd_pr__rf_nfet_g5v0d10v5_bM02 ad=0.42 pd=3.29 as=0.84 ps=6.58 w=3.01 l=0.50 m=2 nrd=40.44 nrs=20.22
vd52b d52b 0 1.8 ac 0
vg52b g52b 0 1.2 ac 0
vs52b s52b 0 0 ac 0
vb52b b52b 0 -0.001 ac 1
* device x53 sky130_fd_pr__rf_nfet_g5v0d10v5_bM02 1.8 1.8 -0.9
x53d d53d g53d s53d b53d sky130_fd_pr__rf_nfet_g5v0d10v5_bM02 ad=0.42 pd=3.29 as=0.84 ps=6.58 w=3.01 l=0.50 m=2 nrd=40.44 nrs=20.22
vd53d d53d 0 1.8 ac 1
vg53d g53d 0 1.8 ac 0
vs53d s53d 0 0 ac 0
vb53d b53d 0 -0.9 ac 0
x53g d53g g53g s53g b53g sky130_fd_pr__rf_nfet_g5v0d10v5_bM02 ad=0.42 pd=3.29 as=0.84 ps=6.58 w=3.01 l=0.50 m=2 nrd=40.44 nrs=20.22
vd53g d53g 0 1.8 ac 0
vg53g g53g 0 1.8 ac 1
vs53g s53g 0 0 ac 0
vb53g b53g 0 -0.9 ac 0
x53s d53s g53s s53s b53s sky130_fd_pr__rf_nfet_g5v0d10v5_bM02 ad=0.42 pd=3.29 as=0.84 ps=6.58 w=3.01 l=0.50 m=2 nrd=40.44 nrs=20.22
vd53s d53s 0 1.8 ac 0
vg53s g53s 0 1.8 ac 0
vs53s s53s 0 0 ac 1
vb53s b53s 0 -0.9 ac 0
x53b d53b g53b s53b b53b sky130_fd_pr__rf_nfet_g5v0d10v5_bM02 ad=0.42 pd=3.29 as=0.84 ps=6.58 w=3.01 l=0.50 m=2 nrd=40.44 nrs=20.22
vd53b d53b 0 1.8 ac 0
vg53b g53b 0 1.8 ac 0
vs53b s53b 0 0 ac 0
vb53b b53b 0 -0.9 ac 1
* device x54 sky130_fd_pr__rf_nfet_g5v0d10v5_bM02 1.2 0.5 -0.001
x54d d54d g54d s54d b54d sky130_fd_pr__rf_nfet_g5v0d10v5_bM02 ad=0.42 pd=3.29 as=0.84 ps=6.58 w=3.01 l=0.50 m=2 nrd=40.44 nrs=20.22
vd54d d54d 0 1.2 ac 1
vg54d g54d 0 0.5 ac 0
vs54d s54d 0 0 ac 0
vb54d b54d 0 -0.001 ac 0
x54g d54g g54g s54g b54g sky130_fd_pr__rf_nfet_g5v0d10v5_bM02 ad=0.42 pd=3.29 as=0.84 ps=6.58 w=3.01 l=0.50 m=2 nrd=40.44 nrs=20.22
vd54g d54g 0 1.2 ac 0
vg54g g54g 0 0.5 ac 1
vs54g s54g 0 0 ac 0
vb54g b54g 0 -0.001 ac 0
x54s d54s g54s s54s b54s sky130_fd_pr__rf_nfet_g5v0d10v5_bM02 ad=0.42 pd=3.29 as=0.84 ps=6.58 w=3.01 l=0.50 m=2 nrd=40.44 nrs=20.22
vd54s d54s 0 1.2 ac 0
vg54s g54s 0 0.5 ac 0
vs54s s54s 0 0 ac 1
vb54s b54s 0 -0.001 ac 0
x54b d54b g54b s54b b54b sky130_fd_pr__rf_nfet_g5v0d10v5_bM02 ad=0.42 pd=3.29 as=0.84 ps=6.58 w=3.01 l=0.50 m=2 nrd=40.44 nrs=20.22
vd54b d54b 0 1.2 ac 0
vg54b g54b 0 0.5 ac 0
vs54b s54b 0 0 ac 0
vb54b b54b 0 -0.001 ac 1
* device x55 sky130_fd_pr__rf_nfet_g5v0d10v5_bM02 -0.6 1.2 -1
x55d d55d g55d s55d b55d sky130_fd_pr__rf_nfet_g5v0d10v5_bM02 ad=0.42 pd=3.29 as=0.84 ps=6.58 w=3.01 l=0.50 m=2 nrd=40.44 nrs=20.22
vd55d d55d 0 -0.6 ac 1
vg55d g55d 0 1.2 ac 0
vs55d s55d 0 0 ac 0
vb55d b55d 0 -1 ac 0
x55g d55g g55g s55g b55g sky130_fd_pr__rf_nfet_g5v0d10v5_bM02 ad=0.42 pd=3.29 as=0.84 ps=6.58 w=3.01 l=0.50 m=2 nrd=40.44 nrs=20.22
vd55g d55g 0 -0.6 ac 0
vg55g g55g 0 1.2 ac 1
vs55g s55g 0 0 ac 0
vb55g b55g 0 -1 ac 0
x55s d55s g55s s55s b55s sky130_fd_pr__rf_nfet_g5v0d10v5_bM02 ad=0.42 pd=3.29 as=0.84 ps=6.58 w=3.01 l=0.50 m=2 nrd=40.44 nrs=20.22
vd55s d55s 0 -0.6 ac 0
vg55s g55s 0 1.2 ac 0
vs55s s55s 0 0 ac 1
vb55s b55s 0 -1 ac 0
x55b d55b g55b s55b b55b sky130_fd_pr__rf_nfet_g5v0d10v5_bM02 ad=0.42 pd=3.29 as=0.84 ps=6.58 w=3.01 l=0.50 m=2 nrd=40.44 nrs=20.22
vd55b d55b 0 -0.6 ac 0
vg55b g55b 0 1.2 ac 0
vs55b s55b 0 0 ac 0
vb55b b55b 0 -1 ac 1
* device x56 sky130_fd_pr__rf_nfet_g5v0d10v5_bM02 -1.2 1.8 -1.5
x56d d56d g56d s56d b56d sky130_fd_pr__rf_nfet_g5v0d10v5_bM02 ad=0.42 pd=3.29 as=0.84 ps=6.58 w=3.01 l=0.50 m=2 nrd=40.44 nrs=20.22
vd56d d56d 0 -1.2 ac 1
vg56d g56d 0 1.8 ac 0
vs56d s56d 0 0 ac 0
vb56d b56d 0 -1.5 ac 0
x56g d56g g56g s56g b56g sky130_fd_pr__rf_nfet_g5v0d10v5_bM02 ad=0.42 pd=3.29 as=0.84 ps=6.58 w=3.01 l=0.50 m=2 nrd=40.44 nrs=20.22
vd56g d56g 0 -1.2 ac 0
vg56g g56g 0 1.8 ac 1
vs56g s56g 0 0 ac 0
vb56g b56g 0 -1.5 ac 0
x56s d56s g56s s56s b56s sky130_fd_pr__rf_nfet_g5v0d10v5_bM02 ad=0.42 pd=3.29 as=0.84 ps=6.58 w=3.01 l=0.50 m=2 nrd=40.44 nrs=20.22
vd56s d56s 0 -1.2 ac 0
vg56s g56s 0 1.8 ac 0
vs56s s56s 0 0 ac 1
vb56s b56s 0 -1.5 ac 0
x56b d56b g56b s56b b56b sky130_fd_pr__rf_nfet_g5v0d10v5_bM02 ad=0.42 pd=3.29 as=0.84 ps=6.58 w=3.01 l=0.50 m=2 nrd=40.44 nrs=20.22
vd56b d56b 0 -1.2 ac 0
vg56b g56b 0 1.8 ac 0
vs56b s56b 0 0 ac 0
vb56b b56b 0 -1.5 ac 1
* device x57 sky130_fd_pr__rf_nfet_g5v0d10v5_bM10 0.05 1.2 -0.001
x57d d57d g57d s57d b57d sky130_fd_pr__rf_nfet_g5v0d10v5_bM10 ad=0.421 pd=3.29 as=0.51 ps=3.948 w=3.01 l=0.50 m=10 nrd=40.44 nrs=33.70
vd57d d57d 0 0.05 ac 1
vg57d g57d 0 1.2 ac 0
vs57d s57d 0 0 ac 0
vb57d b57d 0 -0.001 ac 0
x57g d57g g57g s57g b57g sky130_fd_pr__rf_nfet_g5v0d10v5_bM10 ad=0.421 pd=3.29 as=0.51 ps=3.948 w=3.01 l=0.50 m=10 nrd=40.44 nrs=33.70
vd57g d57g 0 0.05 ac 0
vg57g g57g 0 1.2 ac 1
vs57g s57g 0 0 ac 0
vb57g b57g 0 -0.001 ac 0
x57s d57s g57s s57s b57s sky130_fd_pr__rf_nfet_g5v0d10v5_bM10 ad=0.421 pd=3.29 as=0.51 ps=3.948 w=3.01 l=0.50 m=10 nrd=40.44 nrs=33.70
vd57s d57s 0 0.05 ac 0
vg57s g57s 0 1.2 ac 0
vs57s s57s 0 0 ac 1
vb57s b57s 0 -0.001 ac 0
x57b d57b g57b s57b b57b sky130_fd_pr__rf_nfet_g5v0d10v5_bM10 ad=0.421 pd=3.29 as=0.51 ps=3.948 w=3.01 l=0.50 m=10 nrd=40.44 nrs=33.70
vd57b d57b 0 0.05 ac 0
vg57b g57b 0 1.2 ac 0
vs57b s57b 0 0 ac 0
vb57b b57b 0 -0.001 ac 1
* device x58 sky130_fd_pr__rf_nfet_g5v0d10v5_bM10 0.6 0.9 -0.5
x58d d58d g58d s58d b58d sky130_fd_pr__rf_nfet_g5v0d10v5_bM10 ad=0.421 pd=3.29 as=0.51 ps=3.948 w=3.01 l=0.50 m=10 nrd=40.44 nrs=33.70
vd58d d58d 0 0.6 ac 1
vg58d g58d 0 0.9 ac 0
vs58d s58d 0 0 ac 0
vb58d b58d 0 -0.5 ac 0
x58g d58g g58g s58g b58g sky130_fd_pr__rf_nfet_g5v0d10v5_bM10 ad=0.421 pd=3.29 as=0.51 ps=3.948 w=3.01 l=0.50 m=10 nrd=40.44 nrs=33.70
vd58g d58g 0 0.6 ac 0
vg58g g58g 0 0.9 ac 1
vs58g s58g 0 0 ac 0
vb58g b58g 0 -0.5 ac 0
x58s d58s g58s s58s b58s sky130_fd_pr__rf_nfet_g5v0d10v5_bM10 ad=0.421 pd=3.29 as=0.51 ps=3.948 w=3.01 l=0.50 m=10 nrd=40.44 nrs=33.70
vd58s d58s 0 0.6 ac 0
vg58s g58s 0 0.9 ac 0
vs58s s58s 0 0 ac 1
vb58s b58s 0 -0.5 ac 0
x58b d58b g58b s58b b58b sky130_fd_pr__rf_nfet_g5v0d10v5_bM10 ad=0.421 pd=3.29 as=0.51 ps=3.948 w=3.01 l=0.50 m=10 nrd=40.44 nrs=33.70
vd58b d58b 0 0.6 ac 0
vg58b g58b 0 0.9 ac 0
vs58b s58b 0 0 ac 0
vb58b b58b 0 -0.5 ac 1
* device x59 sky130_fd_pr__rf_nfet_g5v0d10v5_bM10 1.8 1.2 -0.001
x59d d59d g59d s59d b59d sky130_fd_pr__rf_nfet_g5v0d10v5_bM10 ad=0.421 pd=3.29 as=0.51 ps=3.948 w=3.01 l=0.50 m=10 nrd=40.44 nrs=33.70
vd59d d59d 0 1.8 ac 1
vg59d g59d 0 1.2 ac 0
vs59d s59d 0 0 ac 0
vb59d b59d 0 -0.001 ac 0
x59g d59g g59g s59g b59g sky130_fd_pr__rf_nfet_g5v0d10v5_bM10 ad=0.421 pd=3.29 as=0.51 ps=3.948 w=3.01 l=0.50 m=10 nrd=40.44 nrs=33.70
vd59g d59g 0 1.8 ac 0
vg59g g59g 0 1.2 ac 1
vs59g s59g 0 0 ac 0
vb59g b59g 0 -0.001 ac 0
x59s d59s g59s s59s b59s sky130_fd_pr__rf_nfet_g5v0d10v5_bM10 ad=0.421 pd=3.29 as=0.51 ps=3.948 w=3.01 l=0.50 m=10 nrd=40.44 nrs=33.70
vd59s d59s 0 1.8 ac 0
vg59s g59s 0 1.2 ac 0
vs59s s59s 0 0 ac 1
vb59s b59s 0 -0.001 ac 0
x59b d59b g59b s59b b59b sky130_fd_pr__rf_nfet_g5v0d10v5_bM10 ad=0.421 pd=3.29 as=0.51 ps=3.948 w=3.01 l=0.50 m=10 nrd=40.44 nrs=33.70
vd59b d59b 0 1.8 ac 0
vg59b g59b 0 1.2 ac 0
vs59b s59b 0 0 ac 0
vb59b b59b 0 -0.001 ac 1
* device x60 sky130_fd_pr__rf_nfet_g5v0d10v5_bM10 1.8 1.8 -0.9
x60d d60d g60d s60d b60d sky130_fd_pr__rf_nfet_g5v0d10v5_bM10 ad=0.421 pd=3.29 as=0.51 ps=3.948 w=3.01 l=0.50 m=10 nrd=40.44 nrs=33.70
vd60d d60d 0 1.8 ac 1
vg60d g60d 0 1.8 ac 0
vs60d s60d 0 0 ac 0
vb60d b60d 0 -0.9 ac 0
x60g d60g g60g s60g b60g sky130_fd_pr__rf_nfet_g5v0d10v5_bM10 ad=0.421 pd=3.29 as=0.51 ps=3.948 w=3.01 l=0.50 m=10 nrd=40.44 nrs=33.70
vd60g d60g 0 1.8 ac 0
vg60g g60g 0 1.8 ac 1
vs60g s60g 0 0 ac 0
vb60g b60g 0 -0.9 ac 0
x60s d60s g60s s60s b60s sky130_fd_pr__rf_nfet_g5v0d10v5_bM10 ad=0.421 pd=3.29 as=0.51 ps=3.948 w=3.01 l=0.50 m=10 nrd=40.44 nrs=33.70
vd60s d60s 0 1.8 ac 0
vg60s g60s 0 1.8 ac 0
vs60s s60s 0 0 ac 1
vb60s b60s 0 -0.9 ac 0
x60b d60b g60b s60b b60b sky130_fd_pr__rf_nfet_g5v0d10v5_bM10 ad=0.421 pd=3.29 as=0.51 ps=3.948 w=3.01 l=0.50 m=10 nrd=40.44 nrs=33.70
vd60b d60b 0 1.8 ac 0
vg60b g60b 0 1.8 ac 0
vs60b s60b 0 0 ac 0
vb60b b60b 0 -0.9 ac 1
* device x61 sky130_fd_pr__rf_nfet_g5v0d10v5_bM10 1.2 0.5 -0.001
x61d d61d g61d s61d b61d sky130_fd_pr__rf_nfet_g5v0d10v5_bM10 ad=0.421 pd=3.29 as=0.51 ps=3.948 w=3.01 l=0.50 m=10 nrd=40.44 nrs=33.70
vd61d d61d 0 1.2 ac 1
vg61d g61d 0 0.5 ac 0
vs61d s61d 0 0 ac 0
vb61d b61d 0 -0.001 ac 0
x61g d61g g61g s61g b61g sky130_fd_pr__rf_nfet_g5v0d10v5_bM10 ad=0.421 pd=3.29 as=0.51 ps=3.948 w=3.01 l=0.50 m=10 nrd=40.44 nrs=33.70
vd61g d61g 0 1.2 ac 0
vg61g g61g 0 0.5 ac 1
vs61g s61g 0 0 ac 0
vb61g b61g 0 -0.001 ac 0
x61s d61s g61s s61s b61s sky130_fd_pr__rf_nfet_g5v0d10v5_bM10 ad=0.421 pd=3.29 as=0.51 ps=3.948 w=3.01 l=0.50 m=10 nrd=40.44 nrs=33.70
vd61s d61s 0 1.2 ac 0
vg61s g61s 0 0.5 ac 0
vs61s s61s 0 0 ac 1
vb61s b61s 0 -0.001 ac 0
x61b d61b g61b s61b b61b sky130_fd_pr__rf_nfet_g5v0d10v5_bM10 ad=0.421 pd=3.29 as=0.51 ps=3.948 w=3.01 l=0.50 m=10 nrd=40.44 nrs=33.70
vd61b d61b 0 1.2 ac 0
vg61b g61b 0 0.5 ac 0
vs61b s61b 0 0 ac 0
vb61b b61b 0 -0.001 ac 1
* device x62 sky130_fd_pr__rf_nfet_g5v0d10v5_bM10 -0.6 1.2 -1
x62d d62d g62d s62d b62d sky130_fd_pr__rf_nfet_g5v0d10v5_bM10 ad=0.421 pd=3.29 as=0.51 ps=3.948 w=3.01 l=0.50 m=10 nrd=40.44 nrs=33.70
vd62d d62d 0 -0.6 ac 1
vg62d g62d 0 1.2 ac 0
vs62d s62d 0 0 ac 0
vb62d b62d 0 -1 ac 0
x62g d62g g62g s62g b62g sky130_fd_pr__rf_nfet_g5v0d10v5_bM10 ad=0.421 pd=3.29 as=0.51 ps=3.948 w=3.01 l=0.50 m=10 nrd=40.44 nrs=33.70
vd62g d62g 0 -0.6 ac 0
vg62g g62g 0 1.2 ac 1
vs62g s62g 0 0 ac 0
vb62g b62g 0 -1 ac 0
x62s d62s g62s s62s b62s sky130_fd_pr__rf_nfet_g5v0d10v5_bM10 ad=0.421 pd=3.29 as=0.51 ps=3.948 w=3.01 l=0.50 m=10 nrd=40.44 nrs=33.70
vd62s d62s 0 -0.6 ac 0
vg62s g62s 0 1.2 ac 0
vs62s s62s 0 0 ac 1
vb62s b62s 0 -1 ac 0
x62b d62b g62b s62b b62b sky130_fd_pr__rf_nfet_g5v0d10v5_bM10 ad=0.421 pd=3.29 as=0.51 ps=3.948 w=3.01 l=0.50 m=10 nrd=40.44 nrs=33.70
vd62b d62b 0 -0.6 ac 0
vg62b g62b 0 1.2 ac 0
vs62b s62b 0 0 ac 0
vb62b b62b 0 -1 ac 1
* device x63 sky130_fd_pr__rf_nfet_g5v0d10v5_bM10 -1.2 1.8 -1.5
x63d d63d g63d s63d b63d sky130_fd_pr__rf_nfet_g5v0d10v5_bM10 ad=0.421 pd=3.29 as=0.51 ps=3.948 w=3.01 l=0.50 m=10 nrd=40.44 nrs=33.70
vd63d d63d 0 -1.2 ac 1
vg63d g63d 0 1.8 ac 0
vs63d s63d 0 0 ac 0
vb63d b63d 0 -1.5 ac 0
x63g d63g g63g s63g b63g sky130_fd_pr__rf_nfet_g5v0d10v5_bM10 ad=0.421 pd=3.29 as=0.51 ps=3.948 w=3.01 l=0.50 m=10 nrd=40.44 nrs=33.70
vd63g d63g 0 -1.2 ac 0
vg63g g63g 0 1.8 ac 1
vs63g s63g 0 0 ac 0
vb63g b63g 0 -1.5 ac 0
x63s d63s g63s s63s b63s sky130_fd_pr__rf_nfet_g5v0d10v5_bM10 ad=0.421 pd=3.29 as=0.51 ps=3.948 w=3.01 l=0.50 m=10 nrd=40.44 nrs=33.70
vd63s d63s 0 -1.2 ac 0
vg63s g63s 0 1.8 ac 0
vs63s s63s 0 0 ac 1
vb63s b63s 0 -1.5 ac 0
x63b d63b g63b s63b b63b sky130_fd_pr__rf_nfet_g5v0d10v5_bM10 ad=0.421 pd=3.29 as=0.51 ps=3.948 w=3.01 l=0.50 m=10 nrd=40.44 nrs=33.70
vd63b d63b 0 -1.2 ac 0
vg63b g63b 0 1.8 ac 0
vs63b s63b 0 0 ac 0
vb63b b63b 0 -1.5 ac 1
* device x64 sky130_fd_pr__rf_nfet_01v8_lvt_bM02 0.05 1.2 -0.001
x64d d64d g64d s64d b64d sky130_fd_pr__rf_nfet_01v8_lvt_bM02 w=1.65 l=0.15 m=2
vd64d d64d 0 0.05 ac 1
vg64d g64d 0 1.2 ac 0
vs64d s64d 0 0 ac 0
vb64d b64d 0 -0.001 ac 0
x64g d64g g64g s64g b64g sky130_fd_pr__rf_nfet_01v8_lvt_bM02 w=1.65 l=0.15 m=2
vd64g d64g 0 0.05 ac 0
vg64g g64g 0 1.2 ac 1
vs64g s64g 0 0 ac 0
vb64g b64g 0 -0.001 ac 0
x64s d64s g64s s64s b64s sky130_fd_pr__rf_nfet_01v8_lvt_bM02 w=1.65 l=0.15 m=2
vd64s d64s 0 0.05 ac 0
vg64s g64s 0 1.2 ac 0
vs64s s64s 0 0 ac 1
vb64s b64s 0 -0.001 ac 0
x64b d64b g64b s64b b64b sky130_fd_pr__rf_nfet_01v8_lvt_bM02 w=1.65 l=0.15 m=2
vd64b d64b 0 0.05 ac 0
vg64b g64b 0 1.2 ac 0
vs64b s64b 0 0 ac 0
vb64b b64b 0 -0.001 ac 1
* device x65 sky130_fd_pr__rf_nfet_01v8_lvt_bM02 0.6 0.9 -0.5
x65d d65d g65d s65d b65d sky130_fd_pr__rf_nfet_01v8_lvt_bM02 w=1.65 l=0.15 m=2
vd65d d65d 0 0.6 ac 1
vg65d g65d 0 0.9 ac 0
vs65d s65d 0 0 ac 0
vb65d b65d 0 -0.5 ac 0
x65g d65g g65g s65g b65g sky130_fd_pr__rf_nfet_01v8_lvt_bM02 w=1.65 l=0.15 m=2
vd65g d65g 0 0.6 ac 0
vg65g g65g 0 0.9 ac 1
vs65g s65g 0 0 ac 0
vb65g b65g 0 -0.5 ac 0
x65s d65s g65s s65s b65s sky130_fd_pr__rf_nfet_01v8_lvt_bM02 w=1.65 l=0.15 m=2
vd65s d65s 0 0.6 ac 0
vg65s g65s 0 0.9 ac 0
vs65s s65s 0 0 ac 1
vb65s b65s 0 -0.5 ac 0
x65b d65b g65b s65b b65b sky130_fd_pr__rf_nfet_01v8_lvt_bM02 w=1.65 l=0.15 m=2
vd65b d65b 0 0.6 ac 0
vg65b g65b 0 0.9 ac 0
vs65b s65b 0 0 ac 0
vb65b b65b 0 -0.5 ac 1
* device x66 sky130_fd_pr__rf_nfet_01v8_lvt_bM02 1.8 1.2 -0.001
x66d d66d g66d s66d b66d sky130_fd_pr__rf_nfet_01v8_lvt_bM02 w=1.65 l=0.15 m=2
vd66d d66d 0 1.8 ac 1
vg66d g66d 0 1.2 ac 0
vs66d s66d 0 0 ac 0
vb66d b66d 0 -0.001 ac 0
x66g d66g g66g s66g b66g sky130_fd_pr__rf_nfet_01v8_lvt_bM02 w=1.65 l=0.15 m=2
vd66g d66g 0 1.8 ac 0
vg66g g66g 0 1.2 ac 1
vs66g s66g 0 0 ac 0
vb66g b66g 0 -0.001 ac 0
x66s d66s g66s s66s b66s sky130_fd_pr__rf_nfet_01v8_lvt_bM02 w=1.65 l=0.15 m=2
vd66s d66s 0 1.8 ac 0
vg66s g66s 0 1.2 ac 0
vs66s s66s 0 0 ac 1
vb66s b66s 0 -0.001 ac 0
x66b d66b g66b s66b b66b sky130_fd_pr__rf_nfet_01v8_lvt_bM02 w=1.65 l=0.15 m=2
vd66b d66b 0 1.8 ac 0
vg66b g66b 0 1.2 ac 0
vs66b s66b 0 0 ac 0
vb66b b66b 0 -0.001 ac 1
* device x67 sky130_fd_pr__rf_nfet_01v8_lvt_bM02 1.8 1.8 -0.9
x67d d67d g67d s67d b67d sky130_fd_pr__rf_nfet_01v8_lvt_bM02 w=1.65 l=0.15 m=2
vd67d d67d 0 1.8 ac 1
vg67d g67d 0 1.8 ac 0
vs67d s67d 0 0 ac 0
vb67d b67d 0 -0.9 ac 0
x67g d67g g67g s67g b67g sky130_fd_pr__rf_nfet_01v8_lvt_bM02 w=1.65 l=0.15 m=2
vd67g d67g 0 1.8 ac 0
vg67g g67g 0 1.8 ac 1
vs67g s67g 0 0 ac 0
vb67g b67g 0 -0.9 ac 0
x67s d67s g67s s67s b67s sky130_fd_pr__rf_nfet_01v8_lvt_bM02 w=1.65 l=0.15 m=2
vd67s d67s 0 1.8 ac 0
vg67s g67s 0 1.8 ac 0
vs67s s67s 0 0 ac 1
vb67s b67s 0 -0.9 ac 0
x67b d67b g67b s67b b67b sky130_fd_pr__rf_nfet_01v8_lvt_bM02 w=1.65 l=0.15 m=2
vd67b d67b 0 1.8 ac 0
vg67b g67b 0 1.8 ac 0
vs67b s67b 0 0 ac 0
vb67b b67b 0 -0.9 ac 1
* device x68 sky130_fd_pr__rf_nfet_01v8_lvt_bM02 1.2 0.5 -0.001
x68d d68d g68d s68d b68d sky130_fd_pr__rf_nfet_01v8_lvt_bM02 w=1.65 l=0.15 m=2
vd68d d68d 0 1.2 ac 1
vg68d g68d 0 0.5 ac 0
vs68d s68d 0 0 ac 0
vb68d b68d 0 -0.001 ac 0
x68g d68g g68g s68g b68g sky130_fd_pr__rf_nfet_01v8_lvt_bM02 w=1.65 l=0.15 m=2
vd68g d68g 0 1.2 ac 0
vg68g g68g 0 0.5 ac 1
vs68g s68g 0 0 ac 0
vb68g b68g 0 -0.001 ac 0
x68s d68s g68s s68s b68s sky130_fd_pr__rf_nfet_01v8_lvt_bM02 w=1.65 l=0.15 m=2
vd68s d68s 0 1.2 ac 0
vg68s g68s 0 0.5 ac 0
vs68s s68s 0 0 ac 1
vb68s b68s 0 -0.001 ac 0
x68b d68b g68b s68b b68b sky130_fd_pr__rf_nfet_01v8_lvt_bM02 w=1.65 l=0.15 m=2
vd68b d68b 0 1.2 ac 0
vg68b g68b 0 0.5 ac 0
vs68b s68b 0 0 ac 0
vb68b b68b 0 -0.001 ac 1
* device x69 sky130_fd_pr__rf_nfet_01v8_lvt_bM02 -0.6 1.2 -1
x69d d69d g69d s69d b69d sky130_fd_pr__rf_nfet_01v8_lvt_bM02 w=1.65 l=0.15 m=2
vd69d d69d 0 -0.6 ac 1
vg69d g69d 0 1.2 ac 0
vs69d s69d 0 0 ac 0
vb69d b69d 0 -1 ac 0
x69g d69g g69g s69g b69g sky130_fd_pr__rf_nfet_01v8_lvt_bM02 w=1.65 l=0.15 m=2
vd69g d69g 0 -0.6 ac 0
vg69g g69g 0 1.2 ac 1
vs69g s69g 0 0 ac 0
vb69g b69g 0 -1 ac 0
x69s d69s g69s s69s b69s sky130_fd_pr__rf_nfet_01v8_lvt_bM02 w=1.65 l=0.15 m=2
vd69s d69s 0 -0.6 ac 0
vg69s g69s 0 1.2 ac 0
vs69s s69s 0 0 ac 1
vb69s b69s 0 -1 ac 0
x69b d69b g69b s69b b69b sky130_fd_pr__rf_nfet_01v8_lvt_bM02 w=1.65 l=0.15 m=2
vd69b d69b 0 -0.6 ac 0
vg69b g69b 0 1.2 ac 0
vs69b s69b 0 0 ac 0
vb69b b69b 0 -1 ac 1
* device x70 sky130_fd_pr__rf_nfet_01v8_lvt_bM02 -1.2 1.8 -1.5
x70d d70d g70d s70d b70d sky130_fd_pr__rf_nfet_01v8_lvt_bM02 w=1.65 l=0.15 m=2
vd70d d70d 0 -1.2 ac 1
vg70d g70d 0 1.8 ac 0
vs70d s70d 0 0 ac 0
vb70d b70d 0 -1.5 ac 0
x70g d70g g70g s70g b70g sky130_fd_pr__rf_nfet_01v8_lvt_bM02 w=1.65 l=0.15 m=2
vd70g d70g 0 -1.2 ac 0
vg70g g70g 0 1.8 ac 1
vs70g s70g 0 0 ac 0
vb70g b70g 0 -1.5 ac 0
x70s d70s g70s s70s b70s sky130_fd_pr__rf_nfet_01v8_lvt_bM02 w=1.65 l=0.15 m=2
vd70s d70s 0 -1.2 ac 0
vg70s g70s 0 1.8 ac 0
vs70s s70s 0 0 ac 1
vb70s b70s 0 -1.5 ac 0
x70b d70b g70b s70b b70b sky130_fd_pr__rf_nfet_01v8_lvt_bM02 w=1.65 l=0.15 m=2
vd70b d70b 0 -1.2 ac 0
vg70b g70b 0 1.8 ac 0
vs70b s70b 0 0 ac 0
vb70b b70b 0 -1.5 ac 1
* device x71 sky130_fd_pr__rf_nfet_01v8_bM02W3p00 0.05 1.2 -0.001
x71d d71d g71d s71d b71d sky130_fd_pr__rf_nfet_01v8_bM02W3p00 ad=0.421 pd=3.29 as=0.843 ps=6.58 l=0.15 m=2 nrd=40.44 nrs=20.22
vd71d d71d 0 0.05 ac 1
vg71d g71d 0 1.2 ac 0
vs71d s71d 0 0 ac 0
vb71d b71d 0 -0.001 ac 0
x71g d71g g71g s71g b71g sky130_fd_pr__rf_nfet_01v8_bM02W3p00 ad=0.421 pd=3.29 as=0.843 ps=6.58 l=0.15 m=2 nrd=40.44 nrs=20.22
vd71g d71g 0 0.05 ac 0
vg71g g71g 0 1.2 ac 1
vs71g s71g 0 0 ac 0
vb71g b71g 0 -0.001 ac 0
x71s d71s g71s s71s b71s sky130_fd_pr__rf_nfet_01v8_bM02W3p00 ad=0.421 pd=3.29 as=0.843 ps=6.58 l=0.15 m=2 nrd=40.44 nrs=20.22
vd71s d71s 0 0.05 ac 0
vg71s g71s 0 1.2 ac 0
vs71s s71s 0 0 ac 1
vb71s b71s 0 -0.001 ac 0
x71b d71b g71b s71b b71b sky130_fd_pr__rf_nfet_01v8_bM02W3p00 ad=0.421 pd=3.29 as=0.843 ps=6.58 l=0.15 m=2 nrd=40.44 nrs=20.22
vd71b d71b 0 0.05 ac 0
vg71b g71b 0 1.2 ac 0
vs71b s71b 0 0 ac 0
vb71b b71b 0 -0.001 ac 1
* device x72 sky130_fd_pr__rf_nfet_01v8_bM02W3p00 0.6 0.9 -0.5
x72d d72d g72d s72d b72d sky130_fd_pr__rf_nfet_01v8_bM02W3p00 ad=0.421 pd=3.29 as=0.843 ps=6.58 l=0.15 m=2 nrd=40.44 nrs=20.22
vd72d d72d 0 0.6 ac 1
vg72d g72d 0 0.9 ac 0
vs72d s72d 0 0 ac 0
vb72d b72d 0 -0.5 ac 0
x72g d72g g72g s72g b72g sky130_fd_pr__rf_nfet_01v8_bM02W3p00 ad=0.421 pd=3.29 as=0.843 ps=6.58 l=0.15 m=2 nrd=40.44 nrs=20.22
vd72g d72g 0 0.6 ac 0
vg72g g72g 0 0.9 ac 1
vs72g s72g 0 0 ac 0
vb72g b72g 0 -0.5 ac 0
x72s d72s g72s s72s b72s sky130_fd_pr__rf_nfet_01v8_bM02W3p00 ad=0.421 pd=3.29 as=0.843 ps=6.58 l=0.15 m=2 nrd=40.44 nrs=20.22
vd72s d72s 0 0.6 ac 0
vg72s g72s 0 0.9 ac 0
vs72s s72s 0 0 ac 1
vb72s b72s 0 -0.5 ac 0
x72b d72b g72b s72b b72b sky130_fd_pr__rf_nfet_01v8_bM02W3p00 ad=0.421 pd=3.29 as=0.843 ps=6.58 l=0.15 m=2 nrd=40.44 nrs=20.22
vd72b d72b 0 0.6 ac 0
vg72b g72b 0 0.9 ac 0
vs72b s72b 0 0 ac 0
vb72b b72b 0 -0.5 ac 1
* device x73 sky130_fd_pr__rf_nfet_01v8_bM02W3p00 1.8 1.2 -0.001
x73d d73d g73d s73d b73d sky130_fd_pr__rf_nfet_01v8_bM02W3p00 ad=0.421 pd=3.29 as=0.843 ps=6.58 l=0.15 m=2 nrd=40.44 nrs=20.22
vd73d d73d 0 1.8 ac 1
vg73d g73d 0 1.2 ac 0
vs73d s73d 0 0 ac 0
vb73d b73d 0 -0.001 ac 0
x73g d73g g73g s73g b73g sky130_fd_pr__rf_nfet_01v8_bM02W3p00 ad=0.421 pd=3.29 as=0.843 ps=6.58 l=0.15 m=2 nrd=40.44 nrs=20.22
vd73g d73g 0 1.8 ac 0
vg73g g73g 0 1.2 ac 1
vs73g s73g 0 0 ac 0
vb73g b73g 0 -0.001 ac 0
x73s d73s g73s s73s b73s sky130_fd_pr__rf_nfet_01v8_bM02W3p00 ad=0.421 pd=3.29 as=0.843 ps=6.58 l=0.15 m=2 nrd=40.44 nrs=20.22
vd73s d73s 0 1.8 ac 0
vg73s g73s 0 1.2 ac 0
vs73s s73s 0 0 ac 1
vb73s b73s 0 -0.001 ac 0
x73b d73b g73b s73b b73b sky130_fd_pr__rf_nfet_01v8_bM02W3p00 ad=0.421 pd=3.29 as=0.843 ps=6.58 l=0.15 m=2 nrd=40.44 nrs=20.22
vd73b d73b 0 1.8 ac 0
vg73b g73b 0 1.2 ac 0
vs73b s73b 0 0 ac 0
vb73b b73b 0 -0.001 ac 1
* device x74 sky130_fd_pr__rf_nfet_01v8_bM02W3p00 1.8 1.8 -0.9
x74d d74d g74d s74d b74d sky130_fd_pr__rf_nfet_01v8_bM02W3p00 ad=0.421 pd=3.29 as=0.843 ps=6.58 l=0.15 m=2 nrd=40.44 nrs=20.22
vd74d d74d 0 1.8 ac 1
vg74d g74d 0 1.8 ac 0
vs74d s74d 0 0 ac 0
vb74d b74d 0 -0.9 ac 0
x74g d74g g74g s74g b74g sky130_fd_pr__rf_nfet_01v8_bM02W3p00 ad=0.421 pd=3.29 as=0.843 ps=6.58 l=0.15 m=2 nrd=40.44 nrs=20.22
vd74g d74g 0 1.8 ac 0
vg74g g74g 0 1.8 ac 1
vs74g s74g 0 0 ac 0
vb74g b74g 0 -0.9 ac 0
x74s d74s g74s s74s b74s sky130_fd_pr__rf_nfet_01v8_bM02W3p00 ad=0.421 pd=3.29 as=0.843 ps=6.58 l=0.15 m=2 nrd=40.44 nrs=20.22
vd74s d74s 0 1.8 ac 0
vg74s g74s 0 1.8 ac 0
vs74s s74s 0 0 ac 1
vb74s b74s 0 -0.9 ac 0
x74b d74b g74b s74b b74b sky130_fd_pr__rf_nfet_01v8_bM02W3p00 ad=0.421 pd=3.29 as=0.843 ps=6.58 l=0.15 m=2 nrd=40.44 nrs=20.22
vd74b d74b 0 1.8 ac 0
vg74b g74b 0 1.8 ac 0
vs74b s74b 0 0 ac 0
vb74b b74b 0 -0.9 ac 1
* device x75 sky130_fd_pr__rf_nfet_01v8_bM02W3p00 1.2 0.5 -0.001
x75d d75d g75d s75d b75d sky130_fd_pr__rf_nfet_01v8_bM02W3p00 ad=0.421 pd=3.29 as=0.843 ps=6.58 l=0.15 m=2 nrd=40.44 nrs=20.22
vd75d d75d 0 1.2 ac 1
vg75d g75d 0 0.5 ac 0
vs75d s75d 0 0 ac 0
vb75d b75d 0 -0.001 ac 0
x75g d75g g75g s75g b75g sky130_fd_pr__rf_nfet_01v8_bM02W3p00 ad=0.421 pd=3.29 as=0.843 ps=6.58 l=0.15 m=2 nrd=40.44 nrs=20.22
vd75g d75g 0 1.2 ac 0
vg75g g75g 0 0.5 ac 1
vs75g s75g 0 0 ac 0
vb75g b75g 0 -0.001 ac 0
x75s d75s g75s s75s b75s sky130_fd_pr__rf_nfet_01v8_bM02W3p00 ad=0.421 pd=3.29 as=0.843 ps=6.58 l=0.15 m=2 nrd=40.44 nrs=20.22
vd75s d75s 0 1.2 ac 0
vg75s g75s 0 0.5 ac 0
vs75s s75s 0 0 ac 1
vb75s b75s 0 -0.001 ac 0
x75b d75b g75b s75b b75b sky130_fd_pr__rf_nfet_01v8_bM02W3p00 ad=0.421 pd=3.29 as=0.843 ps=6.58 l=0.15 m=2 nrd=40.44 nrs=20.22
vd75b d75b 0 1.2 ac 0
vg75b g75b 0 0.5 ac 0
vs75b s75b 0 0 ac 0
vb75b b75b 0 -0.001 ac 1
* device x76 sky130_fd_pr__rf_nfet_01v8_bM02W3p00 -0.6 1.2 -1
x76d d76d g76d s76d b76d sky130_fd_pr__rf_nfet_01v8_bM02W3p00 ad=0.421 pd=3.29 as=0.843 ps=6.58 l=0.15 m=2 nrd=40.44 nrs=20.22
vd76d d76d 0 -0.6 ac 1
vg76d g76d 0 1.2 ac 0
vs76d s76d 0 0 ac 0
vb76d b76d 0 -1 ac 0
x76g d76g g76g s76g b76g sky130_fd_pr__rf_nfet_01v8_bM02W3p00 ad=0.421 pd=3.29 as=0.843 ps=6.58 l=0.15 m=2 nrd=40.44 nrs=20.22
vd76g d76g 0 -0.6 ac 0
vg76g g76g 0 1.2 ac 1
vs76g s76g 0 0 ac 0
vb76g b76g 0 -1 ac 0
x76s d76s g76s s76s b76s sky130_fd_pr__rf_nfet_01v8_bM02W3p00 ad=0.421 pd=3.29 as=0.843 ps=6.58 l=0.15 m=2 nrd=40.44 nrs=20.22
vd76s d76s 0 -0.6 ac 0
vg76s g76s 0 1.2 ac 0
vs76s s76s 0 0 ac 1
vb76s b76s 0 -1 ac 0
x76b d76b g76b s76b b76b sky130_fd_pr__rf_nfet_01v8_bM02W3p00 ad=0.421 pd=3.29 as=0.843 ps=6.58 l=0.15 m=2 nrd=40.44 nrs=20.22
vd76b d76b 0 -0.6 ac 0
vg76b g76b 0 1.2 ac 0
vs76b s76b 0 0 ac 0
vb76b b76b 0 -1 ac 1
* device x77 sky130_fd_pr__rf_nfet_01v8_bM02W3p00 -1.2 1.8 -1.5
x77d d77d g77d s77d b77d sky130_fd_pr__rf_nfet_01v8_bM02W3p00 ad=0.421 pd=3.29 as=0.843 ps=6.58 l=0.15 m=2 nrd=40.44 nrs=20.22
vd77d d77d 0 -1.2 ac 1
vg77d g77d 0 1.8 ac 0
vs77d s77d 0 0 ac 0
vb77d b77d 0 -1.5 ac 0
x77g d77g g77g s77g b77g sky130_fd_pr__rf_nfet_01v8_bM02W3p00 ad=0.421 pd=3.29 as=0.843 ps=6.58 l=0.15 m=2 nrd=40.44 nrs=20.22
vd77g d77g 0 -1.2 ac 0
vg77g g77g 0 1.8 ac 1
vs77g s77g 0 0 ac 0
vb77g b77g 0 -1.5 ac 0
x77s d77s g77s s77s b77s sky130_fd_pr__rf_nfet_01v8_bM02W3p00 ad=0.421 pd=3.29 as=0.843 ps=6.58 l=0.15 m=2 nrd=40.44 nrs=20.22
vd77s d77s 0 -1.2 ac 0
vg77s g77s 0 1.8 ac 0
vs77s s77s 0 0 ac 1
vb77s b77s 0 -1.5 ac 0
x77b d77b g77b s77b b77b sky130_fd_pr__rf_nfet_01v8_bM02W3p00 ad=0.421 pd=3.29 as=0.843 ps=6.58 l=0.15 m=2 nrd=40.44 nrs=20.22
vd77b d77b 0 -1.2 ac 0
vg77b g77b 0 1.8 ac 0
vs77b s77b 0 0 ac 0
vb77b b77b 0 -1.5 ac 1
* device x78 sky130_fd_pr__rf_nfet_01v8_bM02W5p00 0.05 1.2 -0.001
x78d d78d g78d s78d b78d sky130_fd_pr__rf_nfet_01v8_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.15 m=2 nrd=24.27 nrs=12.13
vd78d d78d 0 0.05 ac 1
vg78d g78d 0 1.2 ac 0
vs78d s78d 0 0 ac 0
vb78d b78d 0 -0.001 ac 0
x78g d78g g78g s78g b78g sky130_fd_pr__rf_nfet_01v8_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.15 m=2 nrd=24.27 nrs=12.13
vd78g d78g 0 0.05 ac 0
vg78g g78g 0 1.2 ac 1
vs78g s78g 0 0 ac 0
vb78g b78g 0 -0.001 ac 0
x78s d78s g78s s78s b78s sky130_fd_pr__rf_nfet_01v8_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.15 m=2 nrd=24.27 nrs=12.13
vd78s d78s 0 0.05 ac 0
vg78s g78s 0 1.2 ac 0
vs78s s78s 0 0 ac 1
vb78s b78s 0 -0.001 ac 0
x78b d78b g78b s78b b78b sky130_fd_pr__rf_nfet_01v8_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.15 m=2 nrd=24.27 nrs=12.13
vd78b d78b 0 0.05 ac 0
vg78b g78b 0 1.2 ac 0
vs78b s78b 0 0 ac 0
vb78b b78b 0 -0.001 ac 1
* device x79 sky130_fd_pr__rf_nfet_01v8_bM02W5p00 0.6 0.9 -0.5
x79d d79d g79d s79d b79d sky130_fd_pr__rf_nfet_01v8_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.15 m=2 nrd=24.27 nrs=12.13
vd79d d79d 0 0.6 ac 1
vg79d g79d 0 0.9 ac 0
vs79d s79d 0 0 ac 0
vb79d b79d 0 -0.5 ac 0
x79g d79g g79g s79g b79g sky130_fd_pr__rf_nfet_01v8_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.15 m=2 nrd=24.27 nrs=12.13
vd79g d79g 0 0.6 ac 0
vg79g g79g 0 0.9 ac 1
vs79g s79g 0 0 ac 0
vb79g b79g 0 -0.5 ac 0
x79s d79s g79s s79s b79s sky130_fd_pr__rf_nfet_01v8_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.15 m=2 nrd=24.27 nrs=12.13
vd79s d79s 0 0.6 ac 0
vg79s g79s 0 0.9 ac 0
vs79s s79s 0 0 ac 1
vb79s b79s 0 -0.5 ac 0
x79b d79b g79b s79b b79b sky130_fd_pr__rf_nfet_01v8_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.15 m=2 nrd=24.27 nrs=12.13
vd79b d79b 0 0.6 ac 0
vg79b g79b 0 0.9 ac 0
vs79b s79b 0 0 ac 0
vb79b b79b 0 -0.5 ac 1
* device x80 sky130_fd_pr__rf_nfet_01v8_bM02W5p00 1.8 1.2 -0.001
x80d d80d g80d s80d b80d sky130_fd_pr__rf_nfet_01v8_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.15 m=2 nrd=24.27 nrs=12.13
vd80d d80d 0 1.8 ac 1
vg80d g80d 0 1.2 ac 0
vs80d s80d 0 0 ac 0
vb80d b80d 0 -0.001 ac 0
x80g d80g g80g s80g b80g sky130_fd_pr__rf_nfet_01v8_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.15 m=2 nrd=24.27 nrs=12.13
vd80g d80g 0 1.8 ac 0
vg80g g80g 0 1.2 ac 1
vs80g s80g 0 0 ac 0
vb80g b80g 0 -0.001 ac 0
x80s d80s g80s s80s b80s sky130_fd_pr__rf_nfet_01v8_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.15 m=2 nrd=24.27 nrs=12.13
vd80s d80s 0 1.8 ac 0
vg80s g80s 0 1.2 ac 0
vs80s s80s 0 0 ac 1
vb80s b80s 0 -0.001 ac 0
x80b d80b g80b s80b b80b sky130_fd_pr__rf_nfet_01v8_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.15 m=2 nrd=24.27 nrs=12.13
vd80b d80b 0 1.8 ac 0
vg80b g80b 0 1.2 ac 0
vs80b s80b 0 0 ac 0
vb80b b80b 0 -0.001 ac 1
* device x81 sky130_fd_pr__rf_nfet_01v8_bM02W5p00 1.8 1.8 -0.9
x81d d81d g81d s81d b81d sky130_fd_pr__rf_nfet_01v8_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.15 m=2 nrd=24.27 nrs=12.13
vd81d d81d 0 1.8 ac 1
vg81d g81d 0 1.8 ac 0
vs81d s81d 0 0 ac 0
vb81d b81d 0 -0.9 ac 0
x81g d81g g81g s81g b81g sky130_fd_pr__rf_nfet_01v8_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.15 m=2 nrd=24.27 nrs=12.13
vd81g d81g 0 1.8 ac 0
vg81g g81g 0 1.8 ac 1
vs81g s81g 0 0 ac 0
vb81g b81g 0 -0.9 ac 0
x81s d81s g81s s81s b81s sky130_fd_pr__rf_nfet_01v8_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.15 m=2 nrd=24.27 nrs=12.13
vd81s d81s 0 1.8 ac 0
vg81s g81s 0 1.8 ac 0
vs81s s81s 0 0 ac 1
vb81s b81s 0 -0.9 ac 0
x81b d81b g81b s81b b81b sky130_fd_pr__rf_nfet_01v8_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.15 m=2 nrd=24.27 nrs=12.13
vd81b d81b 0 1.8 ac 0
vg81b g81b 0 1.8 ac 0
vs81b s81b 0 0 ac 0
vb81b b81b 0 -0.9 ac 1
* device x82 sky130_fd_pr__rf_nfet_01v8_bM02W5p00 1.2 0.5 -0.001
x82d d82d g82d s82d b82d sky130_fd_pr__rf_nfet_01v8_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.15 m=2 nrd=24.27 nrs=12.13
vd82d d82d 0 1.2 ac 1
vg82d g82d 0 0.5 ac 0
vs82d s82d 0 0 ac 0
vb82d b82d 0 -0.001 ac 0
x82g d82g g82g s82g b82g sky130_fd_pr__rf_nfet_01v8_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.15 m=2 nrd=24.27 nrs=12.13
vd82g d82g 0 1.2 ac 0
vg82g g82g 0 0.5 ac 1
vs82g s82g 0 0 ac 0
vb82g b82g 0 -0.001 ac 0
x82s d82s g82s s82s b82s sky130_fd_pr__rf_nfet_01v8_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.15 m=2 nrd=24.27 nrs=12.13
vd82s d82s 0 1.2 ac 0
vg82s g82s 0 0.5 ac 0
vs82s s82s 0 0 ac 1
vb82s b82s 0 -0.001 ac 0
x82b d82b g82b s82b b82b sky130_fd_pr__rf_nfet_01v8_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.15 m=2 nrd=24.27 nrs=12.13
vd82b d82b 0 1.2 ac 0
vg82b g82b 0 0.5 ac 0
vs82b s82b 0 0 ac 0
vb82b b82b 0 -0.001 ac 1
* device x83 sky130_fd_pr__rf_nfet_01v8_bM02W5p00 -0.6 1.2 -1
x83d d83d g83d s83d b83d sky130_fd_pr__rf_nfet_01v8_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.15 m=2 nrd=24.27 nrs=12.13
vd83d d83d 0 -0.6 ac 1
vg83d g83d 0 1.2 ac 0
vs83d s83d 0 0 ac 0
vb83d b83d 0 -1 ac 0
x83g d83g g83g s83g b83g sky130_fd_pr__rf_nfet_01v8_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.15 m=2 nrd=24.27 nrs=12.13
vd83g d83g 0 -0.6 ac 0
vg83g g83g 0 1.2 ac 1
vs83g s83g 0 0 ac 0
vb83g b83g 0 -1 ac 0
x83s d83s g83s s83s b83s sky130_fd_pr__rf_nfet_01v8_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.15 m=2 nrd=24.27 nrs=12.13
vd83s d83s 0 -0.6 ac 0
vg83s g83s 0 1.2 ac 0
vs83s s83s 0 0 ac 1
vb83s b83s 0 -1 ac 0
x83b d83b g83b s83b b83b sky130_fd_pr__rf_nfet_01v8_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.15 m=2 nrd=24.27 nrs=12.13
vd83b d83b 0 -0.6 ac 0
vg83b g83b 0 1.2 ac 0
vs83b s83b 0 0 ac 0
vb83b b83b 0 -1 ac 1
* device x84 sky130_fd_pr__rf_nfet_01v8_bM02W5p00 -1.2 1.8 -1.5
x84d d84d g84d s84d b84d sky130_fd_pr__rf_nfet_01v8_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.15 m=2 nrd=24.27 nrs=12.13
vd84d d84d 0 -1.2 ac 1
vg84d g84d 0 1.8 ac 0
vs84d s84d 0 0 ac 0
vb84d b84d 0 -1.5 ac 0
x84g d84g g84g s84g b84g sky130_fd_pr__rf_nfet_01v8_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.15 m=2 nrd=24.27 nrs=12.13
vd84g d84g 0 -1.2 ac 0
vg84g g84g 0 1.8 ac 1
vs84g s84g 0 0 ac 0
vb84g b84g 0 -1.5 ac 0
x84s d84s g84s s84s b84s sky130_fd_pr__rf_nfet_01v8_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.15 m=2 nrd=24.27 nrs=12.13
vd84s d84s 0 -1.2 ac 0
vg84s g84s 0 1.8 ac 0
vs84s s84s 0 0 ac 1
vb84s b84s 0 -1.5 ac 0
x84b d84b g84b s84b b84b sky130_fd_pr__rf_nfet_01v8_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.15 m=2 nrd=24.27 nrs=12.13
vd84b d84b 0 -1.2 ac 0
vg84b g84b 0 1.8 ac 0
vs84b s84b 0 0 ac 0
vb84b b84b 0 -1.5 ac 1
* device x85 sky130_fd_pr__rf_nfet_01v8_bM04W3p00 0.05 1.2 -0.001
x85d d85d g85d s85d b85d sky130_fd_pr__rf_nfet_01v8_bM04W3p00 ad=0.421 pd=3.29 as=0.632 ps=4.94 l=0.15 m=4 nrd=40.44 nrs=26.96
vd85d d85d 0 0.05 ac 1
vg85d g85d 0 1.2 ac 0
vs85d s85d 0 0 ac 0
vb85d b85d 0 -0.001 ac 0
x85g d85g g85g s85g b85g sky130_fd_pr__rf_nfet_01v8_bM04W3p00 ad=0.421 pd=3.29 as=0.632 ps=4.94 l=0.15 m=4 nrd=40.44 nrs=26.96
vd85g d85g 0 0.05 ac 0
vg85g g85g 0 1.2 ac 1
vs85g s85g 0 0 ac 0
vb85g b85g 0 -0.001 ac 0
x85s d85s g85s s85s b85s sky130_fd_pr__rf_nfet_01v8_bM04W3p00 ad=0.421 pd=3.29 as=0.632 ps=4.94 l=0.15 m=4 nrd=40.44 nrs=26.96
vd85s d85s 0 0.05 ac 0
vg85s g85s 0 1.2 ac 0
vs85s s85s 0 0 ac 1
vb85s b85s 0 -0.001 ac 0
x85b d85b g85b s85b b85b sky130_fd_pr__rf_nfet_01v8_bM04W3p00 ad=0.421 pd=3.29 as=0.632 ps=4.94 l=0.15 m=4 nrd=40.44 nrs=26.96
vd85b d85b 0 0.05 ac 0
vg85b g85b 0 1.2 ac 0
vs85b s85b 0 0 ac 0
vb85b b85b 0 -0.001 ac 1
* device x86 sky130_fd_pr__rf_nfet_01v8_bM04W3p00 0.6 0.9 -0.5
x86d d86d g86d s86d b86d sky130_fd_pr__rf_nfet_01v8_bM04W3p00 ad=0.421 pd=3.29 as=0.632 ps=4.94 l=0.15 m=4 nrd=40.44 nrs=26.96
vd86d d86d 0 0.6 ac 1
vg86d g86d 0 0.9 ac 0
vs86d s86d 0 0 ac 0
vb86d b86d 0 -0.5 ac 0
x86g d86g g86g s86g b86g sky130_fd_pr__rf_nfet_01v8_bM04W3p00 ad=0.421 pd=3.29 as=0.632 ps=4.94 l=0.15 m=4 nrd=40.44 nrs=26.96
vd86g d86g 0 0.6 ac 0
vg86g g86g 0 0.9 ac 1
vs86g s86g 0 0 ac 0
vb86g b86g 0 -0.5 ac 0
x86s d86s g86s s86s b86s sky130_fd_pr__rf_nfet_01v8_bM04W3p00 ad=0.421 pd=3.29 as=0.632 ps=4.94 l=0.15 m=4 nrd=40.44 nrs=26.96
vd86s d86s 0 0.6 ac 0
vg86s g86s 0 0.9 ac 0
vs86s s86s 0 0 ac 1
vb86s b86s 0 -0.5 ac 0
x86b d86b g86b s86b b86b sky130_fd_pr__rf_nfet_01v8_bM04W3p00 ad=0.421 pd=3.29 as=0.632 ps=4.94 l=0.15 m=4 nrd=40.44 nrs=26.96
vd86b d86b 0 0.6 ac 0
vg86b g86b 0 0.9 ac 0
vs86b s86b 0 0 ac 0
vb86b b86b 0 -0.5 ac 1
* device x87 sky130_fd_pr__rf_nfet_01v8_bM04W3p00 1.8 1.2 -0.001
x87d d87d g87d s87d b87d sky130_fd_pr__rf_nfet_01v8_bM04W3p00 ad=0.421 pd=3.29 as=0.632 ps=4.94 l=0.15 m=4 nrd=40.44 nrs=26.96
vd87d d87d 0 1.8 ac 1
vg87d g87d 0 1.2 ac 0
vs87d s87d 0 0 ac 0
vb87d b87d 0 -0.001 ac 0
x87g d87g g87g s87g b87g sky130_fd_pr__rf_nfet_01v8_bM04W3p00 ad=0.421 pd=3.29 as=0.632 ps=4.94 l=0.15 m=4 nrd=40.44 nrs=26.96
vd87g d87g 0 1.8 ac 0
vg87g g87g 0 1.2 ac 1
vs87g s87g 0 0 ac 0
vb87g b87g 0 -0.001 ac 0
x87s d87s g87s s87s b87s sky130_fd_pr__rf_nfet_01v8_bM04W3p00 ad=0.421 pd=3.29 as=0.632 ps=4.94 l=0.15 m=4 nrd=40.44 nrs=26.96
vd87s d87s 0 1.8 ac 0
vg87s g87s 0 1.2 ac 0
vs87s s87s 0 0 ac 1
vb87s b87s 0 -0.001 ac 0
x87b d87b g87b s87b b87b sky130_fd_pr__rf_nfet_01v8_bM04W3p00 ad=0.421 pd=3.29 as=0.632 ps=4.94 l=0.15 m=4 nrd=40.44 nrs=26.96
vd87b d87b 0 1.8 ac 0
vg87b g87b 0 1.2 ac 0
vs87b s87b 0 0 ac 0
vb87b b87b 0 -0.001 ac 1
* device x88 sky130_fd_pr__rf_nfet_01v8_bM04W3p00 1.8 1.8 -0.9
x88d d88d g88d s88d b88d sky130_fd_pr__rf_nfet_01v8_bM04W3p00 ad=0.421 pd=3.29 as=0.632 ps=4.94 l=0.15 m=4 nrd=40.44 nrs=26.96
vd88d d88d 0 1.8 ac 1
vg88d g88d 0 1.8 ac 0
vs88d s88d 0 0 ac 0
vb88d b88d 0 -0.9 ac 0
x88g d88g g88g s88g b88g sky130_fd_pr__rf_nfet_01v8_bM04W3p00 ad=0.421 pd=3.29 as=0.632 ps=4.94 l=0.15 m=4 nrd=40.44 nrs=26.96
vd88g d88g 0 1.8 ac 0
vg88g g88g 0 1.8 ac 1
vs88g s88g 0 0 ac 0
vb88g b88g 0 -0.9 ac 0
x88s d88s g88s s88s b88s sky130_fd_pr__rf_nfet_01v8_bM04W3p00 ad=0.421 pd=3.29 as=0.632 ps=4.94 l=0.15 m=4 nrd=40.44 nrs=26.96
vd88s d88s 0 1.8 ac 0
vg88s g88s 0 1.8 ac 0
vs88s s88s 0 0 ac 1
vb88s b88s 0 -0.9 ac 0
x88b d88b g88b s88b b88b sky130_fd_pr__rf_nfet_01v8_bM04W3p00 ad=0.421 pd=3.29 as=0.632 ps=4.94 l=0.15 m=4 nrd=40.44 nrs=26.96
vd88b d88b 0 1.8 ac 0
vg88b g88b 0 1.8 ac 0
vs88b s88b 0 0 ac 0
vb88b b88b 0 -0.9 ac 1
* device x89 sky130_fd_pr__rf_nfet_01v8_bM04W3p00 1.2 0.5 -0.001
x89d d89d g89d s89d b89d sky130_fd_pr__rf_nfet_01v8_bM04W3p00 ad=0.421 pd=3.29 as=0.632 ps=4.94 l=0.15 m=4 nrd=40.44 nrs=26.96
vd89d d89d 0 1.2 ac 1
vg89d g89d 0 0.5 ac 0
vs89d s89d 0 0 ac 0
vb89d b89d 0 -0.001 ac 0
x89g d89g g89g s89g b89g sky130_fd_pr__rf_nfet_01v8_bM04W3p00 ad=0.421 pd=3.29 as=0.632 ps=4.94 l=0.15 m=4 nrd=40.44 nrs=26.96
vd89g d89g 0 1.2 ac 0
vg89g g89g 0 0.5 ac 1
vs89g s89g 0 0 ac 0
vb89g b89g 0 -0.001 ac 0
x89s d89s g89s s89s b89s sky130_fd_pr__rf_nfet_01v8_bM04W3p00 ad=0.421 pd=3.29 as=0.632 ps=4.94 l=0.15 m=4 nrd=40.44 nrs=26.96
vd89s d89s 0 1.2 ac 0
vg89s g89s 0 0.5 ac 0
vs89s s89s 0 0 ac 1
vb89s b89s 0 -0.001 ac 0
x89b d89b g89b s89b b89b sky130_fd_pr__rf_nfet_01v8_bM04W3p00 ad=0.421 pd=3.29 as=0.632 ps=4.94 l=0.15 m=4 nrd=40.44 nrs=26.96
vd89b d89b 0 1.2 ac 0
vg89b g89b 0 0.5 ac 0
vs89b s89b 0 0 ac 0
vb89b b89b 0 -0.001 ac 1
* device x90 sky130_fd_pr__rf_nfet_01v8_bM04W3p00 -0.6 1.2 -1
x90d d90d g90d s90d b90d sky130_fd_pr__rf_nfet_01v8_bM04W3p00 ad=0.421 pd=3.29 as=0.632 ps=4.94 l=0.15 m=4 nrd=40.44 nrs=26.96
vd90d d90d 0 -0.6 ac 1
vg90d g90d 0 1.2 ac 0
vs90d s90d 0 0 ac 0
vb90d b90d 0 -1 ac 0
x90g d90g g90g s90g b90g sky130_fd_pr__rf_nfet_01v8_bM04W3p00 ad=0.421 pd=3.29 as=0.632 ps=4.94 l=0.15 m=4 nrd=40.44 nrs=26.96
vd90g d90g 0 -0.6 ac 0
vg90g g90g 0 1.2 ac 1
vs90g s90g 0 0 ac 0
vb90g b90g 0 -1 ac 0
x90s d90s g90s s90s b90s sky130_fd_pr__rf_nfet_01v8_bM04W3p00 ad=0.421 pd=3.29 as=0.632 ps=4.94 l=0.15 m=4 nrd=40.44 nrs=26.96
vd90s d90s 0 -0.6 ac 0
vg90s g90s 0 1.2 ac 0
vs90s s90s 0 0 ac 1
vb90s b90s 0 -1 ac 0
x90b d90b g90b s90b b90b sky130_fd_pr__rf_nfet_01v8_bM04W3p00 ad=0.421 pd=3.29 as=0.632 ps=4.94 l=0.15 m=4 nrd=40.44 nrs=26.96
vd90b d90b 0 -0.6 ac 0
vg90b g90b 0 1.2 ac 0
vs90b s90b 0 0 ac 0
vb90b b90b 0 -1 ac 1
* device x91 sky130_fd_pr__rf_nfet_01v8_bM04W3p00 -1.2 1.8 -1.5
x91d d91d g91d s91d b91d sky130_fd_pr__rf_nfet_01v8_bM04W3p00 ad=0.421 pd=3.29 as=0.632 ps=4.94 l=0.15 m=4 nrd=40.44 nrs=26.96
vd91d d91d 0 -1.2 ac 1
vg91d g91d 0 1.8 ac 0
vs91d s91d 0 0 ac 0
vb91d b91d 0 -1.5 ac 0
x91g d91g g91g s91g b91g sky130_fd_pr__rf_nfet_01v8_bM04W3p00 ad=0.421 pd=3.29 as=0.632 ps=4.94 l=0.15 m=4 nrd=40.44 nrs=26.96
vd91g d91g 0 -1.2 ac 0
vg91g g91g 0 1.8 ac 1
vs91g s91g 0 0 ac 0
vb91g b91g 0 -1.5 ac 0
x91s d91s g91s s91s b91s sky130_fd_pr__rf_nfet_01v8_bM04W3p00 ad=0.421 pd=3.29 as=0.632 ps=4.94 l=0.15 m=4 nrd=40.44 nrs=26.96
vd91s d91s 0 -1.2 ac 0
vg91s g91s 0 1.8 ac 0
vs91s s91s 0 0 ac 1
vb91s b91s 0 -1.5 ac 0
x91b d91b g91b s91b b91b sky130_fd_pr__rf_nfet_01v8_bM04W3p00 ad=0.421 pd=3.29 as=0.632 ps=4.94 l=0.15 m=4 nrd=40.44 nrs=26.96
vd91b d91b 0 -1.2 ac 0
vg91b g91b 0 1.8 ac 0
vs91b s91b 0 0 ac 0
vb91b b91b 0 -1.5 ac 1
* device x92 sky130_fd_pr__rf_nfet_01v8_bM04W5p00 0.05 1.2 -0.001
x92d d92d g92d s92d b92d sky130_fd_pr__rf_nfet_01v8_bM04W5p00 ad=0.707 pd=5.33 as=1.061 ps=8.00 l=0.15 m=4 nrd=24.27 nrs=16.18
vd92d d92d 0 0.05 ac 1
vg92d g92d 0 1.2 ac 0
vs92d s92d 0 0 ac 0
vb92d b92d 0 -0.001 ac 0
x92g d92g g92g s92g b92g sky130_fd_pr__rf_nfet_01v8_bM04W5p00 ad=0.707 pd=5.33 as=1.061 ps=8.00 l=0.15 m=4 nrd=24.27 nrs=16.18
vd92g d92g 0 0.05 ac 0
vg92g g92g 0 1.2 ac 1
vs92g s92g 0 0 ac 0
vb92g b92g 0 -0.001 ac 0
x92s d92s g92s s92s b92s sky130_fd_pr__rf_nfet_01v8_bM04W5p00 ad=0.707 pd=5.33 as=1.061 ps=8.00 l=0.15 m=4 nrd=24.27 nrs=16.18
vd92s d92s 0 0.05 ac 0
vg92s g92s 0 1.2 ac 0
vs92s s92s 0 0 ac 1
vb92s b92s 0 -0.001 ac 0
x92b d92b g92b s92b b92b sky130_fd_pr__rf_nfet_01v8_bM04W5p00 ad=0.707 pd=5.33 as=1.061 ps=8.00 l=0.15 m=4 nrd=24.27 nrs=16.18
vd92b d92b 0 0.05 ac 0
vg92b g92b 0 1.2 ac 0
vs92b s92b 0 0 ac 0
vb92b b92b 0 -0.001 ac 1
* device x93 sky130_fd_pr__rf_nfet_01v8_bM04W5p00 0.6 0.9 -0.5
x93d d93d g93d s93d b93d sky130_fd_pr__rf_nfet_01v8_bM04W5p00 ad=0.707 pd=5.33 as=1.061 ps=8.00 l=0.15 m=4 nrd=24.27 nrs=16.18
vd93d d93d 0 0.6 ac 1
vg93d g93d 0 0.9 ac 0
vs93d s93d 0 0 ac 0
vb93d b93d 0 -0.5 ac 0
x93g d93g g93g s93g b93g sky130_fd_pr__rf_nfet_01v8_bM04W5p00 ad=0.707 pd=5.33 as=1.061 ps=8.00 l=0.15 m=4 nrd=24.27 nrs=16.18
vd93g d93g 0 0.6 ac 0
vg93g g93g 0 0.9 ac 1
vs93g s93g 0 0 ac 0
vb93g b93g 0 -0.5 ac 0
x93s d93s g93s s93s b93s sky130_fd_pr__rf_nfet_01v8_bM04W5p00 ad=0.707 pd=5.33 as=1.061 ps=8.00 l=0.15 m=4 nrd=24.27 nrs=16.18
vd93s d93s 0 0.6 ac 0
vg93s g93s 0 0.9 ac 0
vs93s s93s 0 0 ac 1
vb93s b93s 0 -0.5 ac 0
x93b d93b g93b s93b b93b sky130_fd_pr__rf_nfet_01v8_bM04W5p00 ad=0.707 pd=5.33 as=1.061 ps=8.00 l=0.15 m=4 nrd=24.27 nrs=16.18
vd93b d93b 0 0.6 ac 0
vg93b g93b 0 0.9 ac 0
vs93b s93b 0 0 ac 0
vb93b b93b 0 -0.5 ac 1
* device x94 sky130_fd_pr__rf_nfet_01v8_bM04W5p00 1.8 1.2 -0.001
x94d d94d g94d s94d b94d sky130_fd_pr__rf_nfet_01v8_bM04W5p00 ad=0.707 pd=5.33 as=1.061 ps=8.00 l=0.15 m=4 nrd=24.27 nrs=16.18
vd94d d94d 0 1.8 ac 1
vg94d g94d 0 1.2 ac 0
vs94d s94d 0 0 ac 0
vb94d b94d 0 -0.001 ac 0
x94g d94g g94g s94g b94g sky130_fd_pr__rf_nfet_01v8_bM04W5p00 ad=0.707 pd=5.33 as=1.061 ps=8.00 l=0.15 m=4 nrd=24.27 nrs=16.18
vd94g d94g 0 1.8 ac 0
vg94g g94g 0 1.2 ac 1
vs94g s94g 0 0 ac 0
vb94g b94g 0 -0.001 ac 0
x94s d94s g94s s94s b94s sky130_fd_pr__rf_nfet_01v8_bM04W5p00 ad=0.707 pd=5.33 as=1.061 ps=8.00 l=0.15 m=4 nrd=24.27 nrs=16.18
vd94s d94s 0 1.8 ac 0
vg94s g94s 0 1.2 ac 0
vs94s s94s 0 0 ac 1
vb94s b94s 0 -0.001 ac 0
x94b d94b g94b s94b b94b sky130_fd_pr__rf_nfet_01v8_bM04W5p00 ad=0.707 pd=5.33 as=1.061 ps=8.00 l=0.15 m=4 nrd=24.27 nrs=16.18
vd94b d94b 0 1.8 ac 0
vg94b g94b 0 1.2 ac 0
vs94b s94b 0 0 ac 0
vb94b b94b 0 -0.001 ac 1
* device x95 sky130_fd_pr__rf_nfet_01v8_bM04W5p00 1.8 1.8 -0.9
x95d d95d g95d s95d b95d sky130_fd_pr__rf_nfet_01v8_bM04W5p00 ad=0.707 pd=5.33 as=1.061 ps=8.00 l=0.15 m=4 nrd=24.27 nrs=16.18
vd95d d95d 0 1.8 ac 1
vg95d g95d 0 1.8 ac 0
vs95d s95d 0 0 ac 0
vb95d b95d 0 -0.9 ac 0
x95g d95g g95g s95g b95g sky130_fd_pr__rf_nfet_01v8_bM04W5p00 ad=0.707 pd=5.33 as=1.061 ps=8.00 l=0.15 m=4 nrd=24.27 nrs=16.18
vd95g d95g 0 1.8 ac 0
vg95g g95g 0 1.8 ac 1
vs95g s95g 0 0 ac 0
vb95g b95g 0 -0.9 ac 0
x95s d95s g95s s95s b95s sky130_fd_pr__rf_nfet_01v8_bM04W5p00 ad=0.707 pd=5.33 as=1.061 ps=8.00 l=0.15 m=4 nrd=24.27 nrs=16.18
vd95s d95s 0 1.8 ac 0
vg95s g95s 0 1.8 ac 0
vs95s s95s 0 0 ac 1
vb95s b95s 0 -0.9 ac 0
x95b d95b g95b s95b b95b sky130_fd_pr__rf_nfet_01v8_bM04W5p00 ad=0.707 pd=5.33 as=1.061 ps=8.00 l=0.15 m=4 nrd=24.27 nrs=16.18
vd95b d95b 0 1.8 ac 0
vg95b g95b 0 1.8 ac 0
vs95b s95b 0 0 ac 0
vb95b b95b 0 -0.9 ac 1
* device x96 sky130_fd_pr__rf_nfet_01v8_bM04W5p00 1.2 0.5 -0.001
x96d d96d g96d s96d b96d sky130_fd_pr__rf_nfet_01v8_bM04W5p00 ad=0.707 pd=5.33 as=1.061 ps=8.00 l=0.15 m=4 nrd=24.27 nrs=16.18
vd96d d96d 0 1.2 ac 1
vg96d g96d 0 0.5 ac 0
vs96d s96d 0 0 ac 0
vb96d b96d 0 -0.001 ac 0
x96g d96g g96g s96g b96g sky130_fd_pr__rf_nfet_01v8_bM04W5p00 ad=0.707 pd=5.33 as=1.061 ps=8.00 l=0.15 m=4 nrd=24.27 nrs=16.18
vd96g d96g 0 1.2 ac 0
vg96g g96g 0 0.5 ac 1
vs96g s96g 0 0 ac 0
vb96g b96g 0 -0.001 ac 0
x96s d96s g96s s96s b96s sky130_fd_pr__rf_nfet_01v8_bM04W5p00 ad=0.707 pd=5.33 as=1.061 ps=8.00 l=0.15 m=4 nrd=24.27 nrs=16.18
vd96s d96s 0 1.2 ac 0
vg96s g96s 0 0.5 ac 0
vs96s s96s 0 0 ac 1
vb96s b96s 0 -0.001 ac 0
x96b d96b g96b s96b b96b sky130_fd_pr__rf_nfet_01v8_bM04W5p00 ad=0.707 pd=5.33 as=1.061 ps=8.00 l=0.15 m=4 nrd=24.27 nrs=16.18
vd96b d96b 0 1.2 ac 0
vg96b g96b 0 0.5 ac 0
vs96b s96b 0 0 ac 0
vb96b b96b 0 -0.001 ac 1
* device x97 sky130_fd_pr__rf_nfet_01v8_bM04W5p00 -0.6 1.2 -1
x97d d97d g97d s97d b97d sky130_fd_pr__rf_nfet_01v8_bM04W5p00 ad=0.707 pd=5.33 as=1.061 ps=8.00 l=0.15 m=4 nrd=24.27 nrs=16.18
vd97d d97d 0 -0.6 ac 1
vg97d g97d 0 1.2 ac 0
vs97d s97d 0 0 ac 0
vb97d b97d 0 -1 ac 0
x97g d97g g97g s97g b97g sky130_fd_pr__rf_nfet_01v8_bM04W5p00 ad=0.707 pd=5.33 as=1.061 ps=8.00 l=0.15 m=4 nrd=24.27 nrs=16.18
vd97g d97g 0 -0.6 ac 0
vg97g g97g 0 1.2 ac 1
vs97g s97g 0 0 ac 0
vb97g b97g 0 -1 ac 0
x97s d97s g97s s97s b97s sky130_fd_pr__rf_nfet_01v8_bM04W5p00 ad=0.707 pd=5.33 as=1.061 ps=8.00 l=0.15 m=4 nrd=24.27 nrs=16.18
vd97s d97s 0 -0.6 ac 0
vg97s g97s 0 1.2 ac 0
vs97s s97s 0 0 ac 1
vb97s b97s 0 -1 ac 0
x97b d97b g97b s97b b97b sky130_fd_pr__rf_nfet_01v8_bM04W5p00 ad=0.707 pd=5.33 as=1.061 ps=8.00 l=0.15 m=4 nrd=24.27 nrs=16.18
vd97b d97b 0 -0.6 ac 0
vg97b g97b 0 1.2 ac 0
vs97b s97b 0 0 ac 0
vb97b b97b 0 -1 ac 1
* device x98 sky130_fd_pr__rf_nfet_01v8_bM04W5p00 -1.2 1.8 -1.5
x98d d98d g98d s98d b98d sky130_fd_pr__rf_nfet_01v8_bM04W5p00 ad=0.707 pd=5.33 as=1.061 ps=8.00 l=0.15 m=4 nrd=24.27 nrs=16.18
vd98d d98d 0 -1.2 ac 1
vg98d g98d 0 1.8 ac 0
vs98d s98d 0 0 ac 0
vb98d b98d 0 -1.5 ac 0
x98g d98g g98g s98g b98g sky130_fd_pr__rf_nfet_01v8_bM04W5p00 ad=0.707 pd=5.33 as=1.061 ps=8.00 l=0.15 m=4 nrd=24.27 nrs=16.18
vd98g d98g 0 -1.2 ac 0
vg98g g98g 0 1.8 ac 1
vs98g s98g 0 0 ac 0
vb98g b98g 0 -1.5 ac 0
x98s d98s g98s s98s b98s sky130_fd_pr__rf_nfet_01v8_bM04W5p00 ad=0.707 pd=5.33 as=1.061 ps=8.00 l=0.15 m=4 nrd=24.27 nrs=16.18
vd98s d98s 0 -1.2 ac 0
vg98s g98s 0 1.8 ac 0
vs98s s98s 0 0 ac 1
vb98s b98s 0 -1.5 ac 0
x98b d98b g98b s98b b98b sky130_fd_pr__rf_nfet_01v8_bM04W5p00 ad=0.707 pd=5.33 as=1.061 ps=8.00 l=0.15 m=4 nrd=24.27 nrs=16.18
vd98b d98b 0 -1.2 ac 0
vg98b g98b 0 1.8 ac 0
vs98b s98b 0 0 ac 0
vb98b b98b 0 -1.5 ac 1
* device x99 sky130_fd_pr__rf_nfet_01v8_lvt_bM02W3p00 0.05 1.2 -0.001
x99d d99d g99d s99d b99d sky130_fd_pr__rf_nfet_01v8_lvt_bM02W3p00 w=3.00 l=0.15 m=2
vd99d d99d 0 0.05 ac 1
vg99d g99d 0 1.2 ac 0
vs99d s99d 0 0 ac 0
vb99d b99d 0 -0.001 ac 0
x99g d99g g99g s99g b99g sky130_fd_pr__rf_nfet_01v8_lvt_bM02W3p00 w=3.00 l=0.15 m=2
vd99g d99g 0 0.05 ac 0
vg99g g99g 0 1.2 ac 1
vs99g s99g 0 0 ac 0
vb99g b99g 0 -0.001 ac 0
x99s d99s g99s s99s b99s sky130_fd_pr__rf_nfet_01v8_lvt_bM02W3p00 w=3.00 l=0.15 m=2
vd99s d99s 0 0.05 ac 0
vg99s g99s 0 1.2 ac 0
vs99s s99s 0 0 ac 1
vb99s b99s 0 -0.001 ac 0
x99b d99b g99b s99b b99b sky130_fd_pr__rf_nfet_01v8_lvt_bM02W3p00 w=3.00 l=0.15 m=2
vd99b d99b 0 0.05 ac 0
vg99b g99b 0 1.2 ac 0
vs99b s99b 0 0 ac 0
vb99b b99b 0 -0.001 ac 1
* device x100 sky130_fd_pr__rf_nfet_01v8_lvt_bM02W3p00 0.6 0.9 -0.5
x100d d100d g100d s100d b100d sky130_fd_pr__rf_nfet_01v8_lvt_bM02W3p00 w=3.00 l=0.15 m=2
vd100d d100d 0 0.6 ac 1
vg100d g100d 0 0.9 ac 0
vs100d s100d 0 0 ac 0
vb100d b100d 0 -0.5 ac 0
x100g d100g g100g s100g b100g sky130_fd_pr__rf_nfet_01v8_lvt_bM02W3p00 w=3.00 l=0.15 m=2
vd100g d100g 0 0.6 ac 0
vg100g g100g 0 0.9 ac 1
vs100g s100g 0 0 ac 0
vb100g b100g 0 -0.5 ac 0
x100s d100s g100s s100s b100s sky130_fd_pr__rf_nfet_01v8_lvt_bM02W3p00 w=3.00 l=0.15 m=2
vd100s d100s 0 0.6 ac 0
vg100s g100s 0 0.9 ac 0
vs100s s100s 0 0 ac 1
vb100s b100s 0 -0.5 ac 0
x100b d100b g100b s100b b100b sky130_fd_pr__rf_nfet_01v8_lvt_bM02W3p00 w=3.00 l=0.15 m=2
vd100b d100b 0 0.6 ac 0
vg100b g100b 0 0.9 ac 0
vs100b s100b 0 0 ac 0
vb100b b100b 0 -0.5 ac 1
* device x101 sky130_fd_pr__rf_nfet_01v8_lvt_bM02W3p00 1.8 1.2 -0.001
x101d d101d g101d s101d b101d sky130_fd_pr__rf_nfet_01v8_lvt_bM02W3p00 w=3.00 l=0.15 m=2
vd101d d101d 0 1.8 ac 1
vg101d g101d 0 1.2 ac 0
vs101d s101d 0 0 ac 0
vb101d b101d 0 -0.001 ac 0
x101g d101g g101g s101g b101g sky130_fd_pr__rf_nfet_01v8_lvt_bM02W3p00 w=3.00 l=0.15 m=2
vd101g d101g 0 1.8 ac 0
vg101g g101g 0 1.2 ac 1
vs101g s101g 0 0 ac 0
vb101g b101g 0 -0.001 ac 0
x101s d101s g101s s101s b101s sky130_fd_pr__rf_nfet_01v8_lvt_bM02W3p00 w=3.00 l=0.15 m=2
vd101s d101s 0 1.8 ac 0
vg101s g101s 0 1.2 ac 0
vs101s s101s 0 0 ac 1
vb101s b101s 0 -0.001 ac 0
x101b d101b g101b s101b b101b sky130_fd_pr__rf_nfet_01v8_lvt_bM02W3p00 w=3.00 l=0.15 m=2
vd101b d101b 0 1.8 ac 0
vg101b g101b 0 1.2 ac 0
vs101b s101b 0 0 ac 0
vb101b b101b 0 -0.001 ac 1
* device x102 sky130_fd_pr__rf_nfet_01v8_lvt_bM02W3p00 1.8 1.8 -0.9
x102d d102d g102d s102d b102d sky130_fd_pr__rf_nfet_01v8_lvt_bM02W3p00 w=3.00 l=0.15 m=2
vd102d d102d 0 1.8 ac 1
vg102d g102d 0 1.8 ac 0
vs102d s102d 0 0 ac 0
vb102d b102d 0 -0.9 ac 0
x102g d102g g102g s102g b102g sky130_fd_pr__rf_nfet_01v8_lvt_bM02W3p00 w=3.00 l=0.15 m=2
vd102g d102g 0 1.8 ac 0
vg102g g102g 0 1.8 ac 1
vs102g s102g 0 0 ac 0
vb102g b102g 0 -0.9 ac 0
x102s d102s g102s s102s b102s sky130_fd_pr__rf_nfet_01v8_lvt_bM02W3p00 w=3.00 l=0.15 m=2
vd102s d102s 0 1.8 ac 0
vg102s g102s 0 1.8 ac 0
vs102s s102s 0 0 ac 1
vb102s b102s 0 -0.9 ac 0
x102b d102b g102b s102b b102b sky130_fd_pr__rf_nfet_01v8_lvt_bM02W3p00 w=3.00 l=0.15 m=2
vd102b d102b 0 1.8 ac 0
vg102b g102b 0 1.8 ac 0
vs102b s102b 0 0 ac 0
vb102b b102b 0 -0.9 ac 1
* device x103 sky130_fd_pr__rf_nfet_01v8_lvt_bM02W3p00 1.2 0.5 -0.001
x103d d103d g103d s103d b103d sky130_fd_pr__rf_nfet_01v8_lvt_bM02W3p00 w=3.00 l=0.15 m=2
vd103d d103d 0 1.2 ac 1
vg103d g103d 0 0.5 ac 0
vs103d s103d 0 0 ac 0
vb103d b103d 0 -0.001 ac 0
x103g d103g g103g s103g b103g sky130_fd_pr__rf_nfet_01v8_lvt_bM02W3p00 w=3.00 l=0.15 m=2
vd103g d103g 0 1.2 ac 0
vg103g g103g 0 0.5 ac 1
vs103g s103g 0 0 ac 0
vb103g b103g 0 -0.001 ac 0
x103s d103s g103s s103s b103s sky130_fd_pr__rf_nfet_01v8_lvt_bM02W3p00 w=3.00 l=0.15 m=2
vd103s d103s 0 1.2 ac 0
vg103s g103s 0 0.5 ac 0
vs103s s103s 0 0 ac 1
vb103s b103s 0 -0.001 ac 0
x103b d103b g103b s103b b103b sky130_fd_pr__rf_nfet_01v8_lvt_bM02W3p00 w=3.00 l=0.15 m=2
vd103b d103b 0 1.2 ac 0
vg103b g103b 0 0.5 ac 0
vs103b s103b 0 0 ac 0
vb103b b103b 0 -0.001 ac 1
* device x104 sky130_fd_pr__rf_nfet_01v8_lvt_bM02W3p00 -0.6 1.2 -1
x104d d104d g104d s104d b104d sky130_fd_pr__rf_nfet_01v8_lvt_bM02W3p00 w=3.00 l=0.15 m=2
vd104d d104d 0 -0.6 ac 1
vg104d g104d 0 1.2 ac 0
vs104d s104d 0 0 ac 0
vb104d b104d 0 -1 ac 0
x104g d104g g104g s104g b104g sky130_fd_pr__rf_nfet_01v8_lvt_bM02W3p00 w=3.00 l=0.15 m=2
vd104g d104g 0 -0.6 ac 0
vg104g g104g 0 1.2 ac 1
vs104g s104g 0 0 ac 0
vb104g b104g 0 -1 ac 0
x104s d104s g104s s104s b104s sky130_fd_pr__rf_nfet_01v8_lvt_bM02W3p00 w=3.00 l=0.15 m=2
vd104s d104s 0 -0.6 ac 0
vg104s g104s 0 1.2 ac 0
vs104s s104s 0 0 ac 1
vb104s b104s 0 -1 ac 0
x104b d104b g104b s104b b104b sky130_fd_pr__rf_nfet_01v8_lvt_bM02W3p00 w=3.00 l=0.15 m=2
vd104b d104b 0 -0.6 ac 0
vg104b g104b 0 1.2 ac 0
vs104b s104b 0 0 ac 0
vb104b b104b 0 -1 ac 1
* device x105 sky130_fd_pr__rf_nfet_01v8_lvt_bM02W3p00 -1.2 1.8 -1.5
x105d d105d g105d s105d b105d sky130_fd_pr__rf_nfet_01v8_lvt_bM02W3p00 w=3.00 l=0.15 m=2
vd105d d105d 0 -1.2 ac 1
vg105d g105d 0 1.8 ac 0
vs105d s105d 0 0 ac 0
vb105d b105d 0 -1.5 ac 0
x105g d105g g105g s105g b105g sky130_fd_pr__rf_nfet_01v8_lvt_bM02W3p00 w=3.00 l=0.15 m=2
vd105g d105g 0 -1.2 ac 0
vg105g g105g 0 1.8 ac 1
vs105g s105g 0 0 ac 0
vb105g b105g 0 -1.5 ac 0
x105s d105s g105s s105s b105s sky130_fd_pr__rf_nfet_01v8_lvt_bM02W3p00 w=3.00 l=0.15 m=2
vd105s d105s 0 -1.2 ac 0
vg105s g105s 0 1.8 ac 0
vs105s s105s 0 0 ac 1
vb105s b105s 0 -1.5 ac 0
x105b d105b g105b s105b b105b sky130_fd_pr__rf_nfet_01v8_lvt_bM02W3p00 w=3.00 l=0.15 m=2
vd105b d105b 0 -1.2 ac 0
vg105b g105b 0 1.8 ac 0
vs105b s105b 0 0 ac 0
vb105b b105b 0 -1.5 ac 1
* device x106 sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00 0.05 1.2 -0.001
x106d d106d g106d s106d b106d sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00 l=0.15 m=2
vd106d d106d 0 0.05 ac 1
vg106d g106d 0 1.2 ac 0
vs106d s106d 0 0 ac 0
vb106d b106d 0 -0.001 ac 0
x106g d106g g106g s106g b106g sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00 l=0.15 m=2
vd106g d106g 0 0.05 ac 0
vg106g g106g 0 1.2 ac 1
vs106g s106g 0 0 ac 0
vb106g b106g 0 -0.001 ac 0
x106s d106s g106s s106s b106s sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00 l=0.15 m=2
vd106s d106s 0 0.05 ac 0
vg106s g106s 0 1.2 ac 0
vs106s s106s 0 0 ac 1
vb106s b106s 0 -0.001 ac 0
x106b d106b g106b s106b b106b sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00 l=0.15 m=2
vd106b d106b 0 0.05 ac 0
vg106b g106b 0 1.2 ac 0
vs106b s106b 0 0 ac 0
vb106b b106b 0 -0.001 ac 1
* device x107 sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00 0.6 0.9 -0.5
x107d d107d g107d s107d b107d sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00 l=0.15 m=2
vd107d d107d 0 0.6 ac 1
vg107d g107d 0 0.9 ac 0
vs107d s107d 0 0 ac 0
vb107d b107d 0 -0.5 ac 0
x107g d107g g107g s107g b107g sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00 l=0.15 m=2
vd107g d107g 0 0.6 ac 0
vg107g g107g 0 0.9 ac 1
vs107g s107g 0 0 ac 0
vb107g b107g 0 -0.5 ac 0
x107s d107s g107s s107s b107s sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00 l=0.15 m=2
vd107s d107s 0 0.6 ac 0
vg107s g107s 0 0.9 ac 0
vs107s s107s 0 0 ac 1
vb107s b107s 0 -0.5 ac 0
x107b d107b g107b s107b b107b sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00 l=0.15 m=2
vd107b d107b 0 0.6 ac 0
vg107b g107b 0 0.9 ac 0
vs107b s107b 0 0 ac 0
vb107b b107b 0 -0.5 ac 1
* device x108 sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00 1.8 1.2 -0.001
x108d d108d g108d s108d b108d sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00 l=0.15 m=2
vd108d d108d 0 1.8 ac 1
vg108d g108d 0 1.2 ac 0
vs108d s108d 0 0 ac 0
vb108d b108d 0 -0.001 ac 0
x108g d108g g108g s108g b108g sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00 l=0.15 m=2
vd108g d108g 0 1.8 ac 0
vg108g g108g 0 1.2 ac 1
vs108g s108g 0 0 ac 0
vb108g b108g 0 -0.001 ac 0
x108s d108s g108s s108s b108s sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00 l=0.15 m=2
vd108s d108s 0 1.8 ac 0
vg108s g108s 0 1.2 ac 0
vs108s s108s 0 0 ac 1
vb108s b108s 0 -0.001 ac 0
x108b d108b g108b s108b b108b sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00 l=0.15 m=2
vd108b d108b 0 1.8 ac 0
vg108b g108b 0 1.2 ac 0
vs108b s108b 0 0 ac 0
vb108b b108b 0 -0.001 ac 1
* device x109 sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00 1.8 1.8 -0.9
x109d d109d g109d s109d b109d sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00 l=0.15 m=2
vd109d d109d 0 1.8 ac 1
vg109d g109d 0 1.8 ac 0
vs109d s109d 0 0 ac 0
vb109d b109d 0 -0.9 ac 0
x109g d109g g109g s109g b109g sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00 l=0.15 m=2
vd109g d109g 0 1.8 ac 0
vg109g g109g 0 1.8 ac 1
vs109g s109g 0 0 ac 0
vb109g b109g 0 -0.9 ac 0
x109s d109s g109s s109s b109s sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00 l=0.15 m=2
vd109s d109s 0 1.8 ac 0
vg109s g109s 0 1.8 ac 0
vs109s s109s 0 0 ac 1
vb109s b109s 0 -0.9 ac 0
x109b d109b g109b s109b b109b sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00 l=0.15 m=2
vd109b d109b 0 1.8 ac 0
vg109b g109b 0 1.8 ac 0
vs109b s109b 0 0 ac 0
vb109b b109b 0 -0.9 ac 1
* device x110 sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00 1.2 0.5 -0.001
x110d d110d g110d s110d b110d sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00 l=0.15 m=2
vd110d d110d 0 1.2 ac 1
vg110d g110d 0 0.5 ac 0
vs110d s110d 0 0 ac 0
vb110d b110d 0 -0.001 ac 0
x110g d110g g110g s110g b110g sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00 l=0.15 m=2
vd110g d110g 0 1.2 ac 0
vg110g g110g 0 0.5 ac 1
vs110g s110g 0 0 ac 0
vb110g b110g 0 -0.001 ac 0
x110s d110s g110s s110s b110s sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00 l=0.15 m=2
vd110s d110s 0 1.2 ac 0
vg110s g110s 0 0.5 ac 0
vs110s s110s 0 0 ac 1
vb110s b110s 0 -0.001 ac 0
x110b d110b g110b s110b b110b sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00 l=0.15 m=2
vd110b d110b 0 1.2 ac 0
vg110b g110b 0 0.5 ac 0
vs110b s110b 0 0 ac 0
vb110b b110b 0 -0.001 ac 1
* device x111 sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00 -0.6 1.2 -1
x111d d111d g111d s111d b111d sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00 l=0.15 m=2
vd111d d111d 0 -0.6 ac 1
vg111d g111d 0 1.2 ac 0
vs111d s111d 0 0 ac 0
vb111d b111d 0 -1 ac 0
x111g d111g g111g s111g b111g sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00 l=0.15 m=2
vd111g d111g 0 -0.6 ac 0
vg111g g111g 0 1.2 ac 1
vs111g s111g 0 0 ac 0
vb111g b111g 0 -1 ac 0
x111s d111s g111s s111s b111s sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00 l=0.15 m=2
vd111s d111s 0 -0.6 ac 0
vg111s g111s 0 1.2 ac 0
vs111s s111s 0 0 ac 1
vb111s b111s 0 -1 ac 0
x111b d111b g111b s111b b111b sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00 l=0.15 m=2
vd111b d111b 0 -0.6 ac 0
vg111b g111b 0 1.2 ac 0
vs111b s111b 0 0 ac 0
vb111b b111b 0 -1 ac 1
* device x112 sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00 -1.2 1.8 -1.5
x112d d112d g112d s112d b112d sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00 l=0.15 m=2
vd112d d112d 0 -1.2 ac 1
vg112d g112d 0 1.8 ac 0
vs112d s112d 0 0 ac 0
vb112d b112d 0 -1.5 ac 0
x112g d112g g112g s112g b112g sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00 l=0.15 m=2
vd112g d112g 0 -1.2 ac 0
vg112g g112g 0 1.8 ac 1
vs112g s112g 0 0 ac 0
vb112g b112g 0 -1.5 ac 0
x112s d112s g112s s112s b112s sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00 l=0.15 m=2
vd112s d112s 0 -1.2 ac 0
vg112s g112s 0 1.8 ac 0
vs112s s112s 0 0 ac 1
vb112s b112s 0 -1.5 ac 0
x112b d112b g112b s112b b112b sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00 l=0.15 m=2
vd112b d112b 0 -1.2 ac 0
vg112b g112b 0 1.8 ac 0
vs112b s112b 0 0 ac 0
vb112b b112b 0 -1.5 ac 1
* device x113 sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00L0p18 0.05 1.2 -0.001
x113d d113d g113d s113d b113d sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00L0p18 m=2
vd113d d113d 0 0.05 ac 1
vg113d g113d 0 1.2 ac 0
vs113d s113d 0 0 ac 0
vb113d b113d 0 -0.001 ac 0
x113g d113g g113g s113g b113g sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00L0p18 m=2
vd113g d113g 0 0.05 ac 0
vg113g g113g 0 1.2 ac 1
vs113g s113g 0 0 ac 0
vb113g b113g 0 -0.001 ac 0
x113s d113s g113s s113s b113s sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00L0p18 m=2
vd113s d113s 0 0.05 ac 0
vg113s g113s 0 1.2 ac 0
vs113s s113s 0 0 ac 1
vb113s b113s 0 -0.001 ac 0
x113b d113b g113b s113b b113b sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00L0p18 m=2
vd113b d113b 0 0.05 ac 0
vg113b g113b 0 1.2 ac 0
vs113b s113b 0 0 ac 0
vb113b b113b 0 -0.001 ac 1
* device x114 sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00L0p18 0.6 0.9 -0.5
x114d d114d g114d s114d b114d sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00L0p18 m=2
vd114d d114d 0 0.6 ac 1
vg114d g114d 0 0.9 ac 0
vs114d s114d 0 0 ac 0
vb114d b114d 0 -0.5 ac 0
x114g d114g g114g s114g b114g sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00L0p18 m=2
vd114g d114g 0 0.6 ac 0
vg114g g114g 0 0.9 ac 1
vs114g s114g 0 0 ac 0
vb114g b114g 0 -0.5 ac 0
x114s d114s g114s s114s b114s sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00L0p18 m=2
vd114s d114s 0 0.6 ac 0
vg114s g114s 0 0.9 ac 0
vs114s s114s 0 0 ac 1
vb114s b114s 0 -0.5 ac 0
x114b d114b g114b s114b b114b sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00L0p18 m=2
vd114b d114b 0 0.6 ac 0
vg114b g114b 0 0.9 ac 0
vs114b s114b 0 0 ac 0
vb114b b114b 0 -0.5 ac 1
* device x115 sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00L0p18 1.8 1.2 -0.001
x115d d115d g115d s115d b115d sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00L0p18 m=2
vd115d d115d 0 1.8 ac 1
vg115d g115d 0 1.2 ac 0
vs115d s115d 0 0 ac 0
vb115d b115d 0 -0.001 ac 0
x115g d115g g115g s115g b115g sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00L0p18 m=2
vd115g d115g 0 1.8 ac 0
vg115g g115g 0 1.2 ac 1
vs115g s115g 0 0 ac 0
vb115g b115g 0 -0.001 ac 0
x115s d115s g115s s115s b115s sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00L0p18 m=2
vd115s d115s 0 1.8 ac 0
vg115s g115s 0 1.2 ac 0
vs115s s115s 0 0 ac 1
vb115s b115s 0 -0.001 ac 0
x115b d115b g115b s115b b115b sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00L0p18 m=2
vd115b d115b 0 1.8 ac 0
vg115b g115b 0 1.2 ac 0
vs115b s115b 0 0 ac 0
vb115b b115b 0 -0.001 ac 1
* device x116 sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00L0p18 1.8 1.8 -0.9
x116d d116d g116d s116d b116d sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00L0p18 m=2
vd116d d116d 0 1.8 ac 1
vg116d g116d 0 1.8 ac 0
vs116d s116d 0 0 ac 0
vb116d b116d 0 -0.9 ac 0
x116g d116g g116g s116g b116g sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00L0p18 m=2
vd116g d116g 0 1.8 ac 0
vg116g g116g 0 1.8 ac 1
vs116g s116g 0 0 ac 0
vb116g b116g 0 -0.9 ac 0
x116s d116s g116s s116s b116s sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00L0p18 m=2
vd116s d116s 0 1.8 ac 0
vg116s g116s 0 1.8 ac 0
vs116s s116s 0 0 ac 1
vb116s b116s 0 -0.9 ac 0
x116b d116b g116b s116b b116b sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00L0p18 m=2
vd116b d116b 0 1.8 ac 0
vg116b g116b 0 1.8 ac 0
vs116b s116b 0 0 ac 0
vb116b b116b 0 -0.9 ac 1
* device x117 sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00L0p18 1.2 0.5 -0.001
x117d d117d g117d s117d b117d sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00L0p18 m=2
vd117d d117d 0 1.2 ac 1
vg117d g117d 0 0.5 ac 0
vs117d s117d 0 0 ac 0
vb117d b117d 0 -0.001 ac 0
x117g d117g g117g s117g b117g sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00L0p18 m=2
vd117g d117g 0 1.2 ac 0
vg117g g117g 0 0.5 ac 1
vs117g s117g 0 0 ac 0
vb117g b117g 0 -0.001 ac 0
x117s d117s g117s s117s b117s sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00L0p18 m=2
vd117s d117s 0 1.2 ac 0
vg117s g117s 0 0.5 ac 0
vs117s s117s 0 0 ac 1
vb117s b117s 0 -0.001 ac 0
x117b d117b g117b s117b b117b sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00L0p18 m=2
vd117b d117b 0 1.2 ac 0
vg117b g117b 0 0.5 ac 0
vs117b s117b 0 0 ac 0
vb117b b117b 0 -0.001 ac 1
* device x118 sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00L0p18 -0.6 1.2 -1
x118d d118d g118d s118d b118d sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00L0p18 m=2
vd118d d118d 0 -0.6 ac 1
vg118d g118d 0 1.2 ac 0
vs118d s118d 0 0 ac 0
vb118d b118d 0 -1 ac 0
x118g d118g g118g s118g b118g sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00L0p18 m=2
vd118g d118g 0 -0.6 ac 0
vg118g g118g 0 1.2 ac 1
vs118g s118g 0 0 ac 0
vb118g b118g 0 -1 ac 0
x118s d118s g118s s118s b118s sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00L0p18 m=2
vd118s d118s 0 -0.6 ac 0
vg118s g118s 0 1.2 ac 0
vs118s s118s 0 0 ac 1
vb118s b118s 0 -1 ac 0
x118b d118b g118b s118b b118b sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00L0p18 m=2
vd118b d118b 0 -0.6 ac 0
vg118b g118b 0 1.2 ac 0
vs118b s118b 0 0 ac 0
vb118b b118b 0 -1 ac 1
* device x119 sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00L0p18 -1.2 1.8 -1.5
x119d d119d g119d s119d b119d sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00L0p18 m=2
vd119d d119d 0 -1.2 ac 1
vg119d g119d 0 1.8 ac 0
vs119d s119d 0 0 ac 0
vb119d b119d 0 -1.5 ac 0
x119g d119g g119g s119g b119g sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00L0p18 m=2
vd119g d119g 0 -1.2 ac 0
vg119g g119g 0 1.8 ac 1
vs119g s119g 0 0 ac 0
vb119g b119g 0 -1.5 ac 0
x119s d119s g119s s119s b119s sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00L0p18 m=2
vd119s d119s 0 -1.2 ac 0
vg119s g119s 0 1.8 ac 0
vs119s s119s 0 0 ac 1
vb119s b119s 0 -1.5 ac 0
x119b d119b g119b s119b b119b sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00L0p18 m=2
vd119b d119b 0 -1.2 ac 0
vg119b g119b 0 1.8 ac 0
vs119b s119b 0 0 ac 0
vb119b b119b 0 -1.5 ac 1
* device x120 sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00L0p25 0.05 1.2 -0.001
x120d d120d g120d s120d b120d sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00L0p25 m=2
vd120d d120d 0 0.05 ac 1
vg120d g120d 0 1.2 ac 0
vs120d s120d 0 0 ac 0
vb120d b120d 0 -0.001 ac 0
x120g d120g g120g s120g b120g sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00L0p25 m=2
vd120g d120g 0 0.05 ac 0
vg120g g120g 0 1.2 ac 1
vs120g s120g 0 0 ac 0
vb120g b120g 0 -0.001 ac 0
x120s d120s g120s s120s b120s sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00L0p25 m=2
vd120s d120s 0 0.05 ac 0
vg120s g120s 0 1.2 ac 0
vs120s s120s 0 0 ac 1
vb120s b120s 0 -0.001 ac 0
x120b d120b g120b s120b b120b sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00L0p25 m=2
vd120b d120b 0 0.05 ac 0
vg120b g120b 0 1.2 ac 0
vs120b s120b 0 0 ac 0
vb120b b120b 0 -0.001 ac 1
* device x121 sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00L0p25 0.6 0.9 -0.5
x121d d121d g121d s121d b121d sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00L0p25 m=2
vd121d d121d 0 0.6 ac 1
vg121d g121d 0 0.9 ac 0
vs121d s121d 0 0 ac 0
vb121d b121d 0 -0.5 ac 0
x121g d121g g121g s121g b121g sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00L0p25 m=2
vd121g d121g 0 0.6 ac 0
vg121g g121g 0 0.9 ac 1
vs121g s121g 0 0 ac 0
vb121g b121g 0 -0.5 ac 0
x121s d121s g121s s121s b121s sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00L0p25 m=2
vd121s d121s 0 0.6 ac 0
vg121s g121s 0 0.9 ac 0
vs121s s121s 0 0 ac 1
vb121s b121s 0 -0.5 ac 0
x121b d121b g121b s121b b121b sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00L0p25 m=2
vd121b d121b 0 0.6 ac 0
vg121b g121b 0 0.9 ac 0
vs121b s121b 0 0 ac 0
vb121b b121b 0 -0.5 ac 1
* device x122 sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00L0p25 1.8 1.2 -0.001
x122d d122d g122d s122d b122d sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00L0p25 m=2
vd122d d122d 0 1.8 ac 1
vg122d g122d 0 1.2 ac 0
vs122d s122d 0 0 ac 0
vb122d b122d 0 -0.001 ac 0
x122g d122g g122g s122g b122g sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00L0p25 m=2
vd122g d122g 0 1.8 ac 0
vg122g g122g 0 1.2 ac 1
vs122g s122g 0 0 ac 0
vb122g b122g 0 -0.001 ac 0
x122s d122s g122s s122s b122s sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00L0p25 m=2
vd122s d122s 0 1.8 ac 0
vg122s g122s 0 1.2 ac 0
vs122s s122s 0 0 ac 1
vb122s b122s 0 -0.001 ac 0
x122b d122b g122b s122b b122b sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00L0p25 m=2
vd122b d122b 0 1.8 ac 0
vg122b g122b 0 1.2 ac 0
vs122b s122b 0 0 ac 0
vb122b b122b 0 -0.001 ac 1
* device x123 sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00L0p25 1.8 1.8 -0.9
x123d d123d g123d s123d b123d sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00L0p25 m=2
vd123d d123d 0 1.8 ac 1
vg123d g123d 0 1.8 ac 0
vs123d s123d 0 0 ac 0
vb123d b123d 0 -0.9 ac 0
x123g d123g g123g s123g b123g sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00L0p25 m=2
vd123g d123g 0 1.8 ac 0
vg123g g123g 0 1.8 ac 1
vs123g s123g 0 0 ac 0
vb123g b123g 0 -0.9 ac 0
x123s d123s g123s s123s b123s sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00L0p25 m=2
vd123s d123s 0 1.8 ac 0
vg123s g123s 0 1.8 ac 0
vs123s s123s 0 0 ac 1
vb123s b123s 0 -0.9 ac 0
x123b d123b g123b s123b b123b sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00L0p25 m=2
vd123b d123b 0 1.8 ac 0
vg123b g123b 0 1.8 ac 0
vs123b s123b 0 0 ac 0
vb123b b123b 0 -0.9 ac 1
* device x124 sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00L0p25 1.2 0.5 -0.001
x124d d124d g124d s124d b124d sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00L0p25 m=2
vd124d d124d 0 1.2 ac 1
vg124d g124d 0 0.5 ac 0
vs124d s124d 0 0 ac 0
vb124d b124d 0 -0.001 ac 0
x124g d124g g124g s124g b124g sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00L0p25 m=2
vd124g d124g 0 1.2 ac 0
vg124g g124g 0 0.5 ac 1
vs124g s124g 0 0 ac 0
vb124g b124g 0 -0.001 ac 0
x124s d124s g124s s124s b124s sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00L0p25 m=2
vd124s d124s 0 1.2 ac 0
vg124s g124s 0 0.5 ac 0
vs124s s124s 0 0 ac 1
vb124s b124s 0 -0.001 ac 0
x124b d124b g124b s124b b124b sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00L0p25 m=2
vd124b d124b 0 1.2 ac 0
vg124b g124b 0 0.5 ac 0
vs124b s124b 0 0 ac 0
vb124b b124b 0 -0.001 ac 1
* device x125 sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00L0p25 -0.6 1.2 -1
x125d d125d g125d s125d b125d sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00L0p25 m=2
vd125d d125d 0 -0.6 ac 1
vg125d g125d 0 1.2 ac 0
vs125d s125d 0 0 ac 0
vb125d b125d 0 -1 ac 0
x125g d125g g125g s125g b125g sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00L0p25 m=2
vd125g d125g 0 -0.6 ac 0
vg125g g125g 0 1.2 ac 1
vs125g s125g 0 0 ac 0
vb125g b125g 0 -1 ac 0
x125s d125s g125s s125s b125s sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00L0p25 m=2
vd125s d125s 0 -0.6 ac 0
vg125s g125s 0 1.2 ac 0
vs125s s125s 0 0 ac 1
vb125s b125s 0 -1 ac 0
x125b d125b g125b s125b b125b sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00L0p25 m=2
vd125b d125b 0 -0.6 ac 0
vg125b g125b 0 1.2 ac 0
vs125b s125b 0 0 ac 0
vb125b b125b 0 -1 ac 1
* device x126 sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00L0p25 -1.2 1.8 -1.5
x126d d126d g126d s126d b126d sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00L0p25 m=2
vd126d d126d 0 -1.2 ac 1
vg126d g126d 0 1.8 ac 0
vs126d s126d 0 0 ac 0
vb126d b126d 0 -1.5 ac 0
x126g d126g g126g s126g b126g sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00L0p25 m=2
vd126g d126g 0 -1.2 ac 0
vg126g g126g 0 1.8 ac 1
vs126g s126g 0 0 ac 0
vb126g b126g 0 -1.5 ac 0
x126s d126s g126s s126s b126s sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00L0p25 m=2
vd126s d126s 0 -1.2 ac 0
vg126s g126s 0 1.8 ac 0
vs126s s126s 0 0 ac 1
vb126s b126s 0 -1.5 ac 0
x126b d126b g126b s126b b126b sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00L0p25 m=2
vd126b d126b 0 -1.2 ac 0
vg126b g126b 0 1.8 ac 0
vs126b s126b 0 0 ac 0
vb126b b126b 0 -1.5 ac 1
* device x127 sky130_fd_pr__rf_nfet_01v8_lvt_bM04W3p00 0.05 1.2 -0.001
x127d d127d g127d s127d b127d sky130_fd_pr__rf_nfet_01v8_lvt_bM04W3p00 w=3.00 l=0.15 m=4
vd127d d127d 0 0.05 ac 1
vg127d g127d 0 1.2 ac 0
vs127d s127d 0 0 ac 0
vb127d b127d 0 -0.001 ac 0
x127g d127g g127g s127g b127g sky130_fd_pr__rf_nfet_01v8_lvt_bM04W3p00 w=3.00 l=0.15 m=4
vd127g d127g 0 0.05 ac 0
vg127g g127g 0 1.2 ac 1
vs127g s127g 0 0 ac 0
vb127g b127g 0 -0.001 ac 0
x127s d127s g127s s127s b127s sky130_fd_pr__rf_nfet_01v8_lvt_bM04W3p00 w=3.00 l=0.15 m=4
vd127s d127s 0 0.05 ac 0
vg127s g127s 0 1.2 ac 0
vs127s s127s 0 0 ac 1
vb127s b127s 0 -0.001 ac 0
x127b d127b g127b s127b b127b sky130_fd_pr__rf_nfet_01v8_lvt_bM04W3p00 w=3.00 l=0.15 m=4
vd127b d127b 0 0.05 ac 0
vg127b g127b 0 1.2 ac 0
vs127b s127b 0 0 ac 0
vb127b b127b 0 -0.001 ac 1
* device x128 sky130_fd_pr__rf_nfet_01v8_lvt_bM04W3p00 0.6 0.9 -0.5
x128d d128d g128d s128d b128d sky130_fd_pr__rf_nfet_01v8_lvt_bM04W3p00 w=3.00 l=0.15 m=4
vd128d d128d 0 0.6 ac 1
vg128d g128d 0 0.9 ac 0
vs128d s128d 0 0 ac 0
vb128d b128d 0 -0.5 ac 0
x128g d128g g128g s128g b128g sky130_fd_pr__rf_nfet_01v8_lvt_bM04W3p00 w=3.00 l=0.15 m=4
vd128g d128g 0 0.6 ac 0
vg128g g128g 0 0.9 ac 1
vs128g s128g 0 0 ac 0
vb128g b128g 0 -0.5 ac 0
x128s d128s g128s s128s b128s sky130_fd_pr__rf_nfet_01v8_lvt_bM04W3p00 w=3.00 l=0.15 m=4
vd128s d128s 0 0.6 ac 0
vg128s g128s 0 0.9 ac 0
vs128s s128s 0 0 ac 1
vb128s b128s 0 -0.5 ac 0
x128b d128b g128b s128b b128b sky130_fd_pr__rf_nfet_01v8_lvt_bM04W3p00 w=3.00 l=0.15 m=4
vd128b d128b 0 0.6 ac 0
vg128b g128b 0 0.9 ac 0
vs128b s128b 0 0 ac 0
vb128b b128b 0 -0.5 ac 1
* device x129 sky130_fd_pr__rf_nfet_01v8_lvt_bM04W3p00 1.8 1.2 -0.001
x129d d129d g129d s129d b129d sky130_fd_pr__rf_nfet_01v8_lvt_bM04W3p00 w=3.00 l=0.15 m=4
vd129d d129d 0 1.8 ac 1
vg129d g129d 0 1.2 ac 0
vs129d s129d 0 0 ac 0
vb129d b129d 0 -0.001 ac 0
x129g d129g g129g s129g b129g sky130_fd_pr__rf_nfet_01v8_lvt_bM04W3p00 w=3.00 l=0.15 m=4
vd129g d129g 0 1.8 ac 0
vg129g g129g 0 1.2 ac 1
vs129g s129g 0 0 ac 0
vb129g b129g 0 -0.001 ac 0
x129s d129s g129s s129s b129s sky130_fd_pr__rf_nfet_01v8_lvt_bM04W3p00 w=3.00 l=0.15 m=4
vd129s d129s 0 1.8 ac 0
vg129s g129s 0 1.2 ac 0
vs129s s129s 0 0 ac 1
vb129s b129s 0 -0.001 ac 0
x129b d129b g129b s129b b129b sky130_fd_pr__rf_nfet_01v8_lvt_bM04W3p00 w=3.00 l=0.15 m=4
vd129b d129b 0 1.8 ac 0
vg129b g129b 0 1.2 ac 0
vs129b s129b 0 0 ac 0
vb129b b129b 0 -0.001 ac 1
* device x130 sky130_fd_pr__rf_nfet_01v8_lvt_bM04W3p00 1.8 1.8 -0.9
x130d d130d g130d s130d b130d sky130_fd_pr__rf_nfet_01v8_lvt_bM04W3p00 w=3.00 l=0.15 m=4
vd130d d130d 0 1.8 ac 1
vg130d g130d 0 1.8 ac 0
vs130d s130d 0 0 ac 0
vb130d b130d 0 -0.9 ac 0
x130g d130g g130g s130g b130g sky130_fd_pr__rf_nfet_01v8_lvt_bM04W3p00 w=3.00 l=0.15 m=4
vd130g d130g 0 1.8 ac 0
vg130g g130g 0 1.8 ac 1
vs130g s130g 0 0 ac 0
vb130g b130g 0 -0.9 ac 0
x130s d130s g130s s130s b130s sky130_fd_pr__rf_nfet_01v8_lvt_bM04W3p00 w=3.00 l=0.15 m=4
vd130s d130s 0 1.8 ac 0
vg130s g130s 0 1.8 ac 0
vs130s s130s 0 0 ac 1
vb130s b130s 0 -0.9 ac 0
x130b d130b g130b s130b b130b sky130_fd_pr__rf_nfet_01v8_lvt_bM04W3p00 w=3.00 l=0.15 m=4
vd130b d130b 0 1.8 ac 0
vg130b g130b 0 1.8 ac 0
vs130b s130b 0 0 ac 0
vb130b b130b 0 -0.9 ac 1
* device x131 sky130_fd_pr__rf_nfet_01v8_lvt_bM04W3p00 1.2 0.5 -0.001
x131d d131d g131d s131d b131d sky130_fd_pr__rf_nfet_01v8_lvt_bM04W3p00 w=3.00 l=0.15 m=4
vd131d d131d 0 1.2 ac 1
vg131d g131d 0 0.5 ac 0
vs131d s131d 0 0 ac 0
vb131d b131d 0 -0.001 ac 0
x131g d131g g131g s131g b131g sky130_fd_pr__rf_nfet_01v8_lvt_bM04W3p00 w=3.00 l=0.15 m=4
vd131g d131g 0 1.2 ac 0
vg131g g131g 0 0.5 ac 1
vs131g s131g 0 0 ac 0
vb131g b131g 0 -0.001 ac 0
x131s d131s g131s s131s b131s sky130_fd_pr__rf_nfet_01v8_lvt_bM04W3p00 w=3.00 l=0.15 m=4
vd131s d131s 0 1.2 ac 0
vg131s g131s 0 0.5 ac 0
vs131s s131s 0 0 ac 1
vb131s b131s 0 -0.001 ac 0
x131b d131b g131b s131b b131b sky130_fd_pr__rf_nfet_01v8_lvt_bM04W3p00 w=3.00 l=0.15 m=4
vd131b d131b 0 1.2 ac 0
vg131b g131b 0 0.5 ac 0
vs131b s131b 0 0 ac 0
vb131b b131b 0 -0.001 ac 1
* device x132 sky130_fd_pr__rf_nfet_01v8_lvt_bM04W3p00 -0.6 1.2 -1
x132d d132d g132d s132d b132d sky130_fd_pr__rf_nfet_01v8_lvt_bM04W3p00 w=3.00 l=0.15 m=4
vd132d d132d 0 -0.6 ac 1
vg132d g132d 0 1.2 ac 0
vs132d s132d 0 0 ac 0
vb132d b132d 0 -1 ac 0
x132g d132g g132g s132g b132g sky130_fd_pr__rf_nfet_01v8_lvt_bM04W3p00 w=3.00 l=0.15 m=4
vd132g d132g 0 -0.6 ac 0
vg132g g132g 0 1.2 ac 1
vs132g s132g 0 0 ac 0
vb132g b132g 0 -1 ac 0
x132s d132s g132s s132s b132s sky130_fd_pr__rf_nfet_01v8_lvt_bM04W3p00 w=3.00 l=0.15 m=4
vd132s d132s 0 -0.6 ac 0
vg132s g132s 0 1.2 ac 0
vs132s s132s 0 0 ac 1
vb132s b132s 0 -1 ac 0
x132b d132b g132b s132b b132b sky130_fd_pr__rf_nfet_01v8_lvt_bM04W3p00 w=3.00 l=0.15 m=4
vd132b d132b 0 -0.6 ac 0
vg132b g132b 0 1.2 ac 0
vs132b s132b 0 0 ac 0
vb132b b132b 0 -1 ac 1
* device x133 sky130_fd_pr__rf_nfet_01v8_lvt_bM04W3p00 -1.2 1.8 -1.5
x133d d133d g133d s133d b133d sky130_fd_pr__rf_nfet_01v8_lvt_bM04W3p00 w=3.00 l=0.15 m=4
vd133d d133d 0 -1.2 ac 1
vg133d g133d 0 1.8 ac 0
vs133d s133d 0 0 ac 0
vb133d b133d 0 -1.5 ac 0
x133g d133g g133g s133g b133g sky130_fd_pr__rf_nfet_01v8_lvt_bM04W3p00 w=3.00 l=0.15 m=4
vd133g d133g 0 -1.2 ac 0
vg133g g133g 0 1.8 ac 1
vs133g s133g 0 0 ac 0
vb133g b133g 0 -1.5 ac 0
x133s d133s g133s s133s b133s sky130_fd_pr__rf_nfet_01v8_lvt_bM04W3p00 w=3.00 l=0.15 m=4
vd133s d133s 0 -1.2 ac 0
vg133s g133s 0 1.8 ac 0
vs133s s133s 0 0 ac 1
vb133s b133s 0 -1.5 ac 0
x133b d133b g133b s133b b133b sky130_fd_pr__rf_nfet_01v8_lvt_bM04W3p00 w=3.00 l=0.15 m=4
vd133b d133b 0 -1.2 ac 0
vg133b g133b 0 1.8 ac 0
vs133b s133b 0 0 ac 0
vb133b b133b 0 -1.5 ac 1
* device x134 sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00 0.05 1.2 -0.001
x134d d134d g134d s134d b134d sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00 l=0.15 m=4
vd134d d134d 0 0.05 ac 1
vg134d g134d 0 1.2 ac 0
vs134d s134d 0 0 ac 0
vb134d b134d 0 -0.001 ac 0
x134g d134g g134g s134g b134g sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00 l=0.15 m=4
vd134g d134g 0 0.05 ac 0
vg134g g134g 0 1.2 ac 1
vs134g s134g 0 0 ac 0
vb134g b134g 0 -0.001 ac 0
x134s d134s g134s s134s b134s sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00 l=0.15 m=4
vd134s d134s 0 0.05 ac 0
vg134s g134s 0 1.2 ac 0
vs134s s134s 0 0 ac 1
vb134s b134s 0 -0.001 ac 0
x134b d134b g134b s134b b134b sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00 l=0.15 m=4
vd134b d134b 0 0.05 ac 0
vg134b g134b 0 1.2 ac 0
vs134b s134b 0 0 ac 0
vb134b b134b 0 -0.001 ac 1
* device x135 sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00 0.6 0.9 -0.5
x135d d135d g135d s135d b135d sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00 l=0.15 m=4
vd135d d135d 0 0.6 ac 1
vg135d g135d 0 0.9 ac 0
vs135d s135d 0 0 ac 0
vb135d b135d 0 -0.5 ac 0
x135g d135g g135g s135g b135g sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00 l=0.15 m=4
vd135g d135g 0 0.6 ac 0
vg135g g135g 0 0.9 ac 1
vs135g s135g 0 0 ac 0
vb135g b135g 0 -0.5 ac 0
x135s d135s g135s s135s b135s sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00 l=0.15 m=4
vd135s d135s 0 0.6 ac 0
vg135s g135s 0 0.9 ac 0
vs135s s135s 0 0 ac 1
vb135s b135s 0 -0.5 ac 0
x135b d135b g135b s135b b135b sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00 l=0.15 m=4
vd135b d135b 0 0.6 ac 0
vg135b g135b 0 0.9 ac 0
vs135b s135b 0 0 ac 0
vb135b b135b 0 -0.5 ac 1
* device x136 sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00 1.8 1.2 -0.001
x136d d136d g136d s136d b136d sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00 l=0.15 m=4
vd136d d136d 0 1.8 ac 1
vg136d g136d 0 1.2 ac 0
vs136d s136d 0 0 ac 0
vb136d b136d 0 -0.001 ac 0
x136g d136g g136g s136g b136g sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00 l=0.15 m=4
vd136g d136g 0 1.8 ac 0
vg136g g136g 0 1.2 ac 1
vs136g s136g 0 0 ac 0
vb136g b136g 0 -0.001 ac 0
x136s d136s g136s s136s b136s sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00 l=0.15 m=4
vd136s d136s 0 1.8 ac 0
vg136s g136s 0 1.2 ac 0
vs136s s136s 0 0 ac 1
vb136s b136s 0 -0.001 ac 0
x136b d136b g136b s136b b136b sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00 l=0.15 m=4
vd136b d136b 0 1.8 ac 0
vg136b g136b 0 1.2 ac 0
vs136b s136b 0 0 ac 0
vb136b b136b 0 -0.001 ac 1
* device x137 sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00 1.8 1.8 -0.9
x137d d137d g137d s137d b137d sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00 l=0.15 m=4
vd137d d137d 0 1.8 ac 1
vg137d g137d 0 1.8 ac 0
vs137d s137d 0 0 ac 0
vb137d b137d 0 -0.9 ac 0
x137g d137g g137g s137g b137g sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00 l=0.15 m=4
vd137g d137g 0 1.8 ac 0
vg137g g137g 0 1.8 ac 1
vs137g s137g 0 0 ac 0
vb137g b137g 0 -0.9 ac 0
x137s d137s g137s s137s b137s sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00 l=0.15 m=4
vd137s d137s 0 1.8 ac 0
vg137s g137s 0 1.8 ac 0
vs137s s137s 0 0 ac 1
vb137s b137s 0 -0.9 ac 0
x137b d137b g137b s137b b137b sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00 l=0.15 m=4
vd137b d137b 0 1.8 ac 0
vg137b g137b 0 1.8 ac 0
vs137b s137b 0 0 ac 0
vb137b b137b 0 -0.9 ac 1
* device x138 sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00 1.2 0.5 -0.001
x138d d138d g138d s138d b138d sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00 l=0.15 m=4
vd138d d138d 0 1.2 ac 1
vg138d g138d 0 0.5 ac 0
vs138d s138d 0 0 ac 0
vb138d b138d 0 -0.001 ac 0
x138g d138g g138g s138g b138g sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00 l=0.15 m=4
vd138g d138g 0 1.2 ac 0
vg138g g138g 0 0.5 ac 1
vs138g s138g 0 0 ac 0
vb138g b138g 0 -0.001 ac 0
x138s d138s g138s s138s b138s sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00 l=0.15 m=4
vd138s d138s 0 1.2 ac 0
vg138s g138s 0 0.5 ac 0
vs138s s138s 0 0 ac 1
vb138s b138s 0 -0.001 ac 0
x138b d138b g138b s138b b138b sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00 l=0.15 m=4
vd138b d138b 0 1.2 ac 0
vg138b g138b 0 0.5 ac 0
vs138b s138b 0 0 ac 0
vb138b b138b 0 -0.001 ac 1
* device x139 sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00 -0.6 1.2 -1
x139d d139d g139d s139d b139d sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00 l=0.15 m=4
vd139d d139d 0 -0.6 ac 1
vg139d g139d 0 1.2 ac 0
vs139d s139d 0 0 ac 0
vb139d b139d 0 -1 ac 0
x139g d139g g139g s139g b139g sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00 l=0.15 m=4
vd139g d139g 0 -0.6 ac 0
vg139g g139g 0 1.2 ac 1
vs139g s139g 0 0 ac 0
vb139g b139g 0 -1 ac 0
x139s d139s g139s s139s b139s sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00 l=0.15 m=4
vd139s d139s 0 -0.6 ac 0
vg139s g139s 0 1.2 ac 0
vs139s s139s 0 0 ac 1
vb139s b139s 0 -1 ac 0
x139b d139b g139b s139b b139b sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00 l=0.15 m=4
vd139b d139b 0 -0.6 ac 0
vg139b g139b 0 1.2 ac 0
vs139b s139b 0 0 ac 0
vb139b b139b 0 -1 ac 1
* device x140 sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00 -1.2 1.8 -1.5
x140d d140d g140d s140d b140d sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00 l=0.15 m=4
vd140d d140d 0 -1.2 ac 1
vg140d g140d 0 1.8 ac 0
vs140d s140d 0 0 ac 0
vb140d b140d 0 -1.5 ac 0
x140g d140g g140g s140g b140g sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00 l=0.15 m=4
vd140g d140g 0 -1.2 ac 0
vg140g g140g 0 1.8 ac 1
vs140g s140g 0 0 ac 0
vb140g b140g 0 -1.5 ac 0
x140s d140s g140s s140s b140s sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00 l=0.15 m=4
vd140s d140s 0 -1.2 ac 0
vg140s g140s 0 1.8 ac 0
vs140s s140s 0 0 ac 1
vb140s b140s 0 -1.5 ac 0
x140b d140b g140b s140b b140b sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00 l=0.15 m=4
vd140b d140b 0 -1.2 ac 0
vg140b g140b 0 1.8 ac 0
vs140b s140b 0 0 ac 0
vb140b b140b 0 -1.5 ac 1
* device x141 sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00L0p18 0.05 1.2 -0.001
x141d d141d g141d s141d b141d sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00L0p18 m=4
vd141d d141d 0 0.05 ac 1
vg141d g141d 0 1.2 ac 0
vs141d s141d 0 0 ac 0
vb141d b141d 0 -0.001 ac 0
x141g d141g g141g s141g b141g sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00L0p18 m=4
vd141g d141g 0 0.05 ac 0
vg141g g141g 0 1.2 ac 1
vs141g s141g 0 0 ac 0
vb141g b141g 0 -0.001 ac 0
x141s d141s g141s s141s b141s sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00L0p18 m=4
vd141s d141s 0 0.05 ac 0
vg141s g141s 0 1.2 ac 0
vs141s s141s 0 0 ac 1
vb141s b141s 0 -0.001 ac 0
x141b d141b g141b s141b b141b sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00L0p18 m=4
vd141b d141b 0 0.05 ac 0
vg141b g141b 0 1.2 ac 0
vs141b s141b 0 0 ac 0
vb141b b141b 0 -0.001 ac 1
* device x142 sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00L0p18 0.6 0.9 -0.5
x142d d142d g142d s142d b142d sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00L0p18 m=4
vd142d d142d 0 0.6 ac 1
vg142d g142d 0 0.9 ac 0
vs142d s142d 0 0 ac 0
vb142d b142d 0 -0.5 ac 0
x142g d142g g142g s142g b142g sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00L0p18 m=4
vd142g d142g 0 0.6 ac 0
vg142g g142g 0 0.9 ac 1
vs142g s142g 0 0 ac 0
vb142g b142g 0 -0.5 ac 0
x142s d142s g142s s142s b142s sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00L0p18 m=4
vd142s d142s 0 0.6 ac 0
vg142s g142s 0 0.9 ac 0
vs142s s142s 0 0 ac 1
vb142s b142s 0 -0.5 ac 0
x142b d142b g142b s142b b142b sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00L0p18 m=4
vd142b d142b 0 0.6 ac 0
vg142b g142b 0 0.9 ac 0
vs142b s142b 0 0 ac 0
vb142b b142b 0 -0.5 ac 1
* device x143 sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00L0p18 1.8 1.2 -0.001
x143d d143d g143d s143d b143d sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00L0p18 m=4
vd143d d143d 0 1.8 ac 1
vg143d g143d 0 1.2 ac 0
vs143d s143d 0 0 ac 0
vb143d b143d 0 -0.001 ac 0
x143g d143g g143g s143g b143g sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00L0p18 m=4
vd143g d143g 0 1.8 ac 0
vg143g g143g 0 1.2 ac 1
vs143g s143g 0 0 ac 0
vb143g b143g 0 -0.001 ac 0
x143s d143s g143s s143s b143s sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00L0p18 m=4
vd143s d143s 0 1.8 ac 0
vg143s g143s 0 1.2 ac 0
vs143s s143s 0 0 ac 1
vb143s b143s 0 -0.001 ac 0
x143b d143b g143b s143b b143b sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00L0p18 m=4
vd143b d143b 0 1.8 ac 0
vg143b g143b 0 1.2 ac 0
vs143b s143b 0 0 ac 0
vb143b b143b 0 -0.001 ac 1
* device x144 sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00L0p18 1.8 1.8 -0.9
x144d d144d g144d s144d b144d sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00L0p18 m=4
vd144d d144d 0 1.8 ac 1
vg144d g144d 0 1.8 ac 0
vs144d s144d 0 0 ac 0
vb144d b144d 0 -0.9 ac 0
x144g d144g g144g s144g b144g sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00L0p18 m=4
vd144g d144g 0 1.8 ac 0
vg144g g144g 0 1.8 ac 1
vs144g s144g 0 0 ac 0
vb144g b144g 0 -0.9 ac 0
x144s d144s g144s s144s b144s sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00L0p18 m=4
vd144s d144s 0 1.8 ac 0
vg144s g144s 0 1.8 ac 0
vs144s s144s 0 0 ac 1
vb144s b144s 0 -0.9 ac 0
x144b d144b g144b s144b b144b sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00L0p18 m=4
vd144b d144b 0 1.8 ac 0
vg144b g144b 0 1.8 ac 0
vs144b s144b 0 0 ac 0
vb144b b144b 0 -0.9 ac 1
* device x145 sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00L0p18 1.2 0.5 -0.001
x145d d145d g145d s145d b145d sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00L0p18 m=4
vd145d d145d 0 1.2 ac 1
vg145d g145d 0 0.5 ac 0
vs145d s145d 0 0 ac 0
vb145d b145d 0 -0.001 ac 0
x145g d145g g145g s145g b145g sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00L0p18 m=4
vd145g d145g 0 1.2 ac 0
vg145g g145g 0 0.5 ac 1
vs145g s145g 0 0 ac 0
vb145g b145g 0 -0.001 ac 0
x145s d145s g145s s145s b145s sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00L0p18 m=4
vd145s d145s 0 1.2 ac 0
vg145s g145s 0 0.5 ac 0
vs145s s145s 0 0 ac 1
vb145s b145s 0 -0.001 ac 0
x145b d145b g145b s145b b145b sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00L0p18 m=4
vd145b d145b 0 1.2 ac 0
vg145b g145b 0 0.5 ac 0
vs145b s145b 0 0 ac 0
vb145b b145b 0 -0.001 ac 1
* device x146 sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00L0p18 -0.6 1.2 -1
x146d d146d g146d s146d b146d sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00L0p18 m=4
vd146d d146d 0 -0.6 ac 1
vg146d g146d 0 1.2 ac 0
vs146d s146d 0 0 ac 0
vb146d b146d 0 -1 ac 0
x146g d146g g146g s146g b146g sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00L0p18 m=4
vd146g d146g 0 -0.6 ac 0
vg146g g146g 0 1.2 ac 1
vs146g s146g 0 0 ac 0
vb146g b146g 0 -1 ac 0
x146s d146s g146s s146s b146s sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00L0p18 m=4
vd146s d146s 0 -0.6 ac 0
vg146s g146s 0 1.2 ac 0
vs146s s146s 0 0 ac 1
vb146s b146s 0 -1 ac 0
x146b d146b g146b s146b b146b sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00L0p18 m=4
vd146b d146b 0 -0.6 ac 0
vg146b g146b 0 1.2 ac 0
vs146b s146b 0 0 ac 0
vb146b b146b 0 -1 ac 1
* device x147 sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00L0p18 -1.2 1.8 -1.5
x147d d147d g147d s147d b147d sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00L0p18 m=4
vd147d d147d 0 -1.2 ac 1
vg147d g147d 0 1.8 ac 0
vs147d s147d 0 0 ac 0
vb147d b147d 0 -1.5 ac 0
x147g d147g g147g s147g b147g sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00L0p18 m=4
vd147g d147g 0 -1.2 ac 0
vg147g g147g 0 1.8 ac 1
vs147g s147g 0 0 ac 0
vb147g b147g 0 -1.5 ac 0
x147s d147s g147s s147s b147s sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00L0p18 m=4
vd147s d147s 0 -1.2 ac 0
vg147s g147s 0 1.8 ac 0
vs147s s147s 0 0 ac 1
vb147s b147s 0 -1.5 ac 0
x147b d147b g147b s147b b147b sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00L0p18 m=4
vd147b d147b 0 -1.2 ac 0
vg147b g147b 0 1.8 ac 0
vs147b s147b 0 0 ac 0
vb147b b147b 0 -1.5 ac 1
* device x148 sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00L0p25 0.05 1.2 -0.001
x148d d148d g148d s148d b148d sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00L0p25 m=4
vd148d d148d 0 0.05 ac 1
vg148d g148d 0 1.2 ac 0
vs148d s148d 0 0 ac 0
vb148d b148d 0 -0.001 ac 0
x148g d148g g148g s148g b148g sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00L0p25 m=4
vd148g d148g 0 0.05 ac 0
vg148g g148g 0 1.2 ac 1
vs148g s148g 0 0 ac 0
vb148g b148g 0 -0.001 ac 0
x148s d148s g148s s148s b148s sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00L0p25 m=4
vd148s d148s 0 0.05 ac 0
vg148s g148s 0 1.2 ac 0
vs148s s148s 0 0 ac 1
vb148s b148s 0 -0.001 ac 0
x148b d148b g148b s148b b148b sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00L0p25 m=4
vd148b d148b 0 0.05 ac 0
vg148b g148b 0 1.2 ac 0
vs148b s148b 0 0 ac 0
vb148b b148b 0 -0.001 ac 1
* device x149 sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00L0p25 0.6 0.9 -0.5
x149d d149d g149d s149d b149d sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00L0p25 m=4
vd149d d149d 0 0.6 ac 1
vg149d g149d 0 0.9 ac 0
vs149d s149d 0 0 ac 0
vb149d b149d 0 -0.5 ac 0
x149g d149g g149g s149g b149g sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00L0p25 m=4
vd149g d149g 0 0.6 ac 0
vg149g g149g 0 0.9 ac 1
vs149g s149g 0 0 ac 0
vb149g b149g 0 -0.5 ac 0
x149s d149s g149s s149s b149s sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00L0p25 m=4
vd149s d149s 0 0.6 ac 0
vg149s g149s 0 0.9 ac 0
vs149s s149s 0 0 ac 1
vb149s b149s 0 -0.5 ac 0
x149b d149b g149b s149b b149b sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00L0p25 m=4
vd149b d149b 0 0.6 ac 0
vg149b g149b 0 0.9 ac 0
vs149b s149b 0 0 ac 0
vb149b b149b 0 -0.5 ac 1
* device x150 sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00L0p25 1.8 1.2 -0.001
x150d d150d g150d s150d b150d sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00L0p25 m=4
vd150d d150d 0 1.8 ac 1
vg150d g150d 0 1.2 ac 0
vs150d s150d 0 0 ac 0
vb150d b150d 0 -0.001 ac 0
x150g d150g g150g s150g b150g sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00L0p25 m=4
vd150g d150g 0 1.8 ac 0
vg150g g150g 0 1.2 ac 1
vs150g s150g 0 0 ac 0
vb150g b150g 0 -0.001 ac 0
x150s d150s g150s s150s b150s sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00L0p25 m=4
vd150s d150s 0 1.8 ac 0
vg150s g150s 0 1.2 ac 0
vs150s s150s 0 0 ac 1
vb150s b150s 0 -0.001 ac 0
x150b d150b g150b s150b b150b sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00L0p25 m=4
vd150b d150b 0 1.8 ac 0
vg150b g150b 0 1.2 ac 0
vs150b s150b 0 0 ac 0
vb150b b150b 0 -0.001 ac 1
* device x151 sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00L0p25 1.8 1.8 -0.9
x151d d151d g151d s151d b151d sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00L0p25 m=4
vd151d d151d 0 1.8 ac 1
vg151d g151d 0 1.8 ac 0
vs151d s151d 0 0 ac 0
vb151d b151d 0 -0.9 ac 0
x151g d151g g151g s151g b151g sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00L0p25 m=4
vd151g d151g 0 1.8 ac 0
vg151g g151g 0 1.8 ac 1
vs151g s151g 0 0 ac 0
vb151g b151g 0 -0.9 ac 0
x151s d151s g151s s151s b151s sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00L0p25 m=4
vd151s d151s 0 1.8 ac 0
vg151s g151s 0 1.8 ac 0
vs151s s151s 0 0 ac 1
vb151s b151s 0 -0.9 ac 0
x151b d151b g151b s151b b151b sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00L0p25 m=4
vd151b d151b 0 1.8 ac 0
vg151b g151b 0 1.8 ac 0
vs151b s151b 0 0 ac 0
vb151b b151b 0 -0.9 ac 1
* device x152 sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00L0p25 1.2 0.5 -0.001
x152d d152d g152d s152d b152d sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00L0p25 m=4
vd152d d152d 0 1.2 ac 1
vg152d g152d 0 0.5 ac 0
vs152d s152d 0 0 ac 0
vb152d b152d 0 -0.001 ac 0
x152g d152g g152g s152g b152g sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00L0p25 m=4
vd152g d152g 0 1.2 ac 0
vg152g g152g 0 0.5 ac 1
vs152g s152g 0 0 ac 0
vb152g b152g 0 -0.001 ac 0
x152s d152s g152s s152s b152s sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00L0p25 m=4
vd152s d152s 0 1.2 ac 0
vg152s g152s 0 0.5 ac 0
vs152s s152s 0 0 ac 1
vb152s b152s 0 -0.001 ac 0
x152b d152b g152b s152b b152b sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00L0p25 m=4
vd152b d152b 0 1.2 ac 0
vg152b g152b 0 0.5 ac 0
vs152b s152b 0 0 ac 0
vb152b b152b 0 -0.001 ac 1
* device x153 sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00L0p25 -0.6 1.2 -1
x153d d153d g153d s153d b153d sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00L0p25 m=4
vd153d d153d 0 -0.6 ac 1
vg153d g153d 0 1.2 ac 0
vs153d s153d 0 0 ac 0
vb153d b153d 0 -1 ac 0
x153g d153g g153g s153g b153g sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00L0p25 m=4
vd153g d153g 0 -0.6 ac 0
vg153g g153g 0 1.2 ac 1
vs153g s153g 0 0 ac 0
vb153g b153g 0 -1 ac 0
x153s d153s g153s s153s b153s sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00L0p25 m=4
vd153s d153s 0 -0.6 ac 0
vg153s g153s 0 1.2 ac 0
vs153s s153s 0 0 ac 1
vb153s b153s 0 -1 ac 0
x153b d153b g153b s153b b153b sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00L0p25 m=4
vd153b d153b 0 -0.6 ac 0
vg153b g153b 0 1.2 ac 0
vs153b s153b 0 0 ac 0
vb153b b153b 0 -1 ac 1
* device x154 sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00L0p25 -1.2 1.8 -1.5
x154d d154d g154d s154d b154d sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00L0p25 m=4
vd154d d154d 0 -1.2 ac 1
vg154d g154d 0 1.8 ac 0
vs154d s154d 0 0 ac 0
vb154d b154d 0 -1.5 ac 0
x154g d154g g154g s154g b154g sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00L0p25 m=4
vd154g d154g 0 -1.2 ac 0
vg154g g154g 0 1.8 ac 1
vs154g s154g 0 0 ac 0
vb154g b154g 0 -1.5 ac 0
x154s d154s g154s s154s b154s sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00L0p25 m=4
vd154s d154s 0 -1.2 ac 0
vg154s g154s 0 1.8 ac 0
vs154s s154s 0 0 ac 1
vb154s b154s 0 -1.5 ac 0
x154b d154b g154b s154b b154b sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00L0p25 m=4
vd154b d154b 0 -1.2 ac 0
vg154b g154b 0 1.8 ac 0
vs154b s154b 0 0 ac 0
vb154b b154b 0 -1.5 ac 1
* device x155 sky130_fd_pr__rf_nfet_g5v0d10v5_bM02W5p00 0.05 1.2 -0.001
x155d d155d g155d s155d b155d sky130_fd_pr__rf_nfet_g5v0d10v5_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.50 m=2 nrd=24.267 nrs=12.133
vd155d d155d 0 0.05 ac 1
vg155d g155d 0 1.2 ac 0
vs155d s155d 0 0 ac 0
vb155d b155d 0 -0.001 ac 0
x155g d155g g155g s155g b155g sky130_fd_pr__rf_nfet_g5v0d10v5_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.50 m=2 nrd=24.267 nrs=12.133
vd155g d155g 0 0.05 ac 0
vg155g g155g 0 1.2 ac 1
vs155g s155g 0 0 ac 0
vb155g b155g 0 -0.001 ac 0
x155s d155s g155s s155s b155s sky130_fd_pr__rf_nfet_g5v0d10v5_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.50 m=2 nrd=24.267 nrs=12.133
vd155s d155s 0 0.05 ac 0
vg155s g155s 0 1.2 ac 0
vs155s s155s 0 0 ac 1
vb155s b155s 0 -0.001 ac 0
x155b d155b g155b s155b b155b sky130_fd_pr__rf_nfet_g5v0d10v5_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.50 m=2 nrd=24.267 nrs=12.133
vd155b d155b 0 0.05 ac 0
vg155b g155b 0 1.2 ac 0
vs155b s155b 0 0 ac 0
vb155b b155b 0 -0.001 ac 1
* device x156 sky130_fd_pr__rf_nfet_g5v0d10v5_bM02W5p00 0.6 0.9 -0.5
x156d d156d g156d s156d b156d sky130_fd_pr__rf_nfet_g5v0d10v5_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.50 m=2 nrd=24.267 nrs=12.133
vd156d d156d 0 0.6 ac 1
vg156d g156d 0 0.9 ac 0
vs156d s156d 0 0 ac 0
vb156d b156d 0 -0.5 ac 0
x156g d156g g156g s156g b156g sky130_fd_pr__rf_nfet_g5v0d10v5_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.50 m=2 nrd=24.267 nrs=12.133
vd156g d156g 0 0.6 ac 0
vg156g g156g 0 0.9 ac 1
vs156g s156g 0 0 ac 0
vb156g b156g 0 -0.5 ac 0
x156s d156s g156s s156s b156s sky130_fd_pr__rf_nfet_g5v0d10v5_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.50 m=2 nrd=24.267 nrs=12.133
vd156s d156s 0 0.6 ac 0
vg156s g156s 0 0.9 ac 0
vs156s s156s 0 0 ac 1
vb156s b156s 0 -0.5 ac 0
x156b d156b g156b s156b b156b sky130_fd_pr__rf_nfet_g5v0d10v5_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.50 m=2 nrd=24.267 nrs=12.133
vd156b d156b 0 0.6 ac 0
vg156b g156b 0 0.9 ac 0
vs156b s156b 0 0 ac 0
vb156b b156b 0 -0.5 ac 1
* device x157 sky130_fd_pr__rf_nfet_g5v0d10v5_bM02W5p00 1.8 1.2 -0.001
x157d d157d g157d s157d b157d sky130_fd_pr__rf_nfet_g5v0d10v5_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.50 m=2 nrd=24.267 nrs=12.133
vd157d d157d 0 1.8 ac 1
vg157d g157d 0 1.2 ac 0
vs157d s157d 0 0 ac 0
vb157d b157d 0 -0.001 ac 0
x157g d157g g157g s157g b157g sky130_fd_pr__rf_nfet_g5v0d10v5_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.50 m=2 nrd=24.267 nrs=12.133
vd157g d157g 0 1.8 ac 0
vg157g g157g 0 1.2 ac 1
vs157g s157g 0 0 ac 0
vb157g b157g 0 -0.001 ac 0
x157s d157s g157s s157s b157s sky130_fd_pr__rf_nfet_g5v0d10v5_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.50 m=2 nrd=24.267 nrs=12.133
vd157s d157s 0 1.8 ac 0
vg157s g157s 0 1.2 ac 0
vs157s s157s 0 0 ac 1
vb157s b157s 0 -0.001 ac 0
x157b d157b g157b s157b b157b sky130_fd_pr__rf_nfet_g5v0d10v5_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.50 m=2 nrd=24.267 nrs=12.133
vd157b d157b 0 1.8 ac 0
vg157b g157b 0 1.2 ac 0
vs157b s157b 0 0 ac 0
vb157b b157b 0 -0.001 ac 1
* device x158 sky130_fd_pr__rf_nfet_g5v0d10v5_bM02W5p00 1.8 1.8 -0.9
x158d d158d g158d s158d b158d sky130_fd_pr__rf_nfet_g5v0d10v5_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.50 m=2 nrd=24.267 nrs=12.133
vd158d d158d 0 1.8 ac 1
vg158d g158d 0 1.8 ac 0
vs158d s158d 0 0 ac 0
vb158d b158d 0 -0.9 ac 0
x158g d158g g158g s158g b158g sky130_fd_pr__rf_nfet_g5v0d10v5_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.50 m=2 nrd=24.267 nrs=12.133
vd158g d158g 0 1.8 ac 0
vg158g g158g 0 1.8 ac 1
vs158g s158g 0 0 ac 0
vb158g b158g 0 -0.9 ac 0
x158s d158s g158s s158s b158s sky130_fd_pr__rf_nfet_g5v0d10v5_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.50 m=2 nrd=24.267 nrs=12.133
vd158s d158s 0 1.8 ac 0
vg158s g158s 0 1.8 ac 0
vs158s s158s 0 0 ac 1
vb158s b158s 0 -0.9 ac 0
x158b d158b g158b s158b b158b sky130_fd_pr__rf_nfet_g5v0d10v5_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.50 m=2 nrd=24.267 nrs=12.133
vd158b d158b 0 1.8 ac 0
vg158b g158b 0 1.8 ac 0
vs158b s158b 0 0 ac 0
vb158b b158b 0 -0.9 ac 1
* device x159 sky130_fd_pr__rf_nfet_g5v0d10v5_bM02W5p00 1.2 0.5 -0.001
x159d d159d g159d s159d b159d sky130_fd_pr__rf_nfet_g5v0d10v5_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.50 m=2 nrd=24.267 nrs=12.133
vd159d d159d 0 1.2 ac 1
vg159d g159d 0 0.5 ac 0
vs159d s159d 0 0 ac 0
vb159d b159d 0 -0.001 ac 0
x159g d159g g159g s159g b159g sky130_fd_pr__rf_nfet_g5v0d10v5_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.50 m=2 nrd=24.267 nrs=12.133
vd159g d159g 0 1.2 ac 0
vg159g g159g 0 0.5 ac 1
vs159g s159g 0 0 ac 0
vb159g b159g 0 -0.001 ac 0
x159s d159s g159s s159s b159s sky130_fd_pr__rf_nfet_g5v0d10v5_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.50 m=2 nrd=24.267 nrs=12.133
vd159s d159s 0 1.2 ac 0
vg159s g159s 0 0.5 ac 0
vs159s s159s 0 0 ac 1
vb159s b159s 0 -0.001 ac 0
x159b d159b g159b s159b b159b sky130_fd_pr__rf_nfet_g5v0d10v5_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.50 m=2 nrd=24.267 nrs=12.133
vd159b d159b 0 1.2 ac 0
vg159b g159b 0 0.5 ac 0
vs159b s159b 0 0 ac 0
vb159b b159b 0 -0.001 ac 1
* device x160 sky130_fd_pr__rf_nfet_g5v0d10v5_bM02W5p00 -0.6 1.2 -1
x160d d160d g160d s160d b160d sky130_fd_pr__rf_nfet_g5v0d10v5_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.50 m=2 nrd=24.267 nrs=12.133
vd160d d160d 0 -0.6 ac 1
vg160d g160d 0 1.2 ac 0
vs160d s160d 0 0 ac 0
vb160d b160d 0 -1 ac 0
x160g d160g g160g s160g b160g sky130_fd_pr__rf_nfet_g5v0d10v5_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.50 m=2 nrd=24.267 nrs=12.133
vd160g d160g 0 -0.6 ac 0
vg160g g160g 0 1.2 ac 1
vs160g s160g 0 0 ac 0
vb160g b160g 0 -1 ac 0
x160s d160s g160s s160s b160s sky130_fd_pr__rf_nfet_g5v0d10v5_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.50 m=2 nrd=24.267 nrs=12.133
vd160s d160s 0 -0.6 ac 0
vg160s g160s 0 1.2 ac 0
vs160s s160s 0 0 ac 1
vb160s b160s 0 -1 ac 0
x160b d160b g160b s160b b160b sky130_fd_pr__rf_nfet_g5v0d10v5_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.50 m=2 nrd=24.267 nrs=12.133
vd160b d160b 0 -0.6 ac 0
vg160b g160b 0 1.2 ac 0
vs160b s160b 0 0 ac 0
vb160b b160b 0 -1 ac 1
* device x161 sky130_fd_pr__rf_nfet_g5v0d10v5_bM02W5p00 -1.2 1.8 -1.5
x161d d161d g161d s161d b161d sky130_fd_pr__rf_nfet_g5v0d10v5_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.50 m=2 nrd=24.267 nrs=12.133
vd161d d161d 0 -1.2 ac 1
vg161d g161d 0 1.8 ac 0
vs161d s161d 0 0 ac 0
vb161d b161d 0 -1.5 ac 0
x161g d161g g161g s161g b161g sky130_fd_pr__rf_nfet_g5v0d10v5_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.50 m=2 nrd=24.267 nrs=12.133
vd161g d161g 0 -1.2 ac 0
vg161g g161g 0 1.8 ac 1
vs161g s161g 0 0 ac 0
vb161g b161g 0 -1.5 ac 0
x161s d161s g161s s161s b161s sky130_fd_pr__rf_nfet_g5v0d10v5_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.50 m=2 nrd=24.267 nrs=12.133
vd161s d161s 0 -1.2 ac 0
vg161s g161s 0 1.8 ac 0
vs161s s161s 0 0 ac 1
vb161s b161s 0 -1.5 ac 0
x161b d161b g161b s161b b161b sky130_fd_pr__rf_nfet_g5v0d10v5_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.50 m=2 nrd=24.267 nrs=12.133
vd161b d161b 0 -1.2 ac 0
vg161b g161b 0 1.8 ac 0
vs161b s161b 0 0 ac 0
vb161b b161b 0 -1.5 ac 1
* device x162 sky130_fd_pr__rf_nfet_g5v0d10v5_bM04W5p00 0.05 1.2 -0.001
x162d d162d g162d s162d b162d sky130_fd_pr__rf_nfet_g5v0d10v5_bM04W5p00 ad=0.707 pd=5.33 as=1.06 ps=7.995 l=0.50 m=4 nrd=24.267 nrs=16.178
vd162d d162d 0 0.05 ac 1
vg162d g162d 0 1.2 ac 0
vs162d s162d 0 0 ac 0
vb162d b162d 0 -0.001 ac 0
x162g d162g g162g s162g b162g sky130_fd_pr__rf_nfet_g5v0d10v5_bM04W5p00 ad=0.707 pd=5.33 as=1.06 ps=7.995 l=0.50 m=4 nrd=24.267 nrs=16.178
vd162g d162g 0 0.05 ac 0
vg162g g162g 0 1.2 ac 1
vs162g s162g 0 0 ac 0
vb162g b162g 0 -0.001 ac 0
x162s d162s g162s s162s b162s sky130_fd_pr__rf_nfet_g5v0d10v5_bM04W5p00 ad=0.707 pd=5.33 as=1.06 ps=7.995 l=0.50 m=4 nrd=24.267 nrs=16.178
vd162s d162s 0 0.05 ac 0
vg162s g162s 0 1.2 ac 0
vs162s s162s 0 0 ac 1
vb162s b162s 0 -0.001 ac 0
x162b d162b g162b s162b b162b sky130_fd_pr__rf_nfet_g5v0d10v5_bM04W5p00 ad=0.707 pd=5.33 as=1.06 ps=7.995 l=0.50 m=4 nrd=24.267 nrs=16.178
vd162b d162b 0 0.05 ac 0
vg162b g162b 0 1.2 ac 0
vs162b s162b 0 0 ac 0
vb162b b162b 0 -0.001 ac 1
* device x163 sky130_fd_pr__rf_nfet_g5v0d10v5_bM04W5p00 0.6 0.9 -0.5
x163d d163d g163d s163d b163d sky130_fd_pr__rf_nfet_g5v0d10v5_bM04W5p00 ad=0.707 pd=5.33 as=1.06 ps=7.995 l=0.50 m=4 nrd=24.267 nrs=16.178
vd163d d163d 0 0.6 ac 1
vg163d g163d 0 0.9 ac 0
vs163d s163d 0 0 ac 0
vb163d b163d 0 -0.5 ac 0
x163g d163g g163g s163g b163g sky130_fd_pr__rf_nfet_g5v0d10v5_bM04W5p00 ad=0.707 pd=5.33 as=1.06 ps=7.995 l=0.50 m=4 nrd=24.267 nrs=16.178
vd163g d163g 0 0.6 ac 0
vg163g g163g 0 0.9 ac 1
vs163g s163g 0 0 ac 0
vb163g b163g 0 -0.5 ac 0
x163s d163s g163s s163s b163s sky130_fd_pr__rf_nfet_g5v0d10v5_bM04W5p00 ad=0.707 pd=5.33 as=1.06 ps=7.995 l=0.50 m=4 nrd=24.267 nrs=16.178
vd163s d163s 0 0.6 ac 0
vg163s g163s 0 0.9 ac 0
vs163s s163s 0 0 ac 1
vb163s b163s 0 -0.5 ac 0
x163b d163b g163b s163b b163b sky130_fd_pr__rf_nfet_g5v0d10v5_bM04W5p00 ad=0.707 pd=5.33 as=1.06 ps=7.995 l=0.50 m=4 nrd=24.267 nrs=16.178
vd163b d163b 0 0.6 ac 0
vg163b g163b 0 0.9 ac 0
vs163b s163b 0 0 ac 0
vb163b b163b 0 -0.5 ac 1
* device x164 sky130_fd_pr__rf_nfet_g5v0d10v5_bM04W5p00 1.8 1.2 -0.001
x164d d164d g164d s164d b164d sky130_fd_pr__rf_nfet_g5v0d10v5_bM04W5p00 ad=0.707 pd=5.33 as=1.06 ps=7.995 l=0.50 m=4 nrd=24.267 nrs=16.178
vd164d d164d 0 1.8 ac 1
vg164d g164d 0 1.2 ac 0
vs164d s164d 0 0 ac 0
vb164d b164d 0 -0.001 ac 0
x164g d164g g164g s164g b164g sky130_fd_pr__rf_nfet_g5v0d10v5_bM04W5p00 ad=0.707 pd=5.33 as=1.06 ps=7.995 l=0.50 m=4 nrd=24.267 nrs=16.178
vd164g d164g 0 1.8 ac 0
vg164g g164g 0 1.2 ac 1
vs164g s164g 0 0 ac 0
vb164g b164g 0 -0.001 ac 0
x164s d164s g164s s164s b164s sky130_fd_pr__rf_nfet_g5v0d10v5_bM04W5p00 ad=0.707 pd=5.33 as=1.06 ps=7.995 l=0.50 m=4 nrd=24.267 nrs=16.178
vd164s d164s 0 1.8 ac 0
vg164s g164s 0 1.2 ac 0
vs164s s164s 0 0 ac 1
vb164s b164s 0 -0.001 ac 0
x164b d164b g164b s164b b164b sky130_fd_pr__rf_nfet_g5v0d10v5_bM04W5p00 ad=0.707 pd=5.33 as=1.06 ps=7.995 l=0.50 m=4 nrd=24.267 nrs=16.178
vd164b d164b 0 1.8 ac 0
vg164b g164b 0 1.2 ac 0
vs164b s164b 0 0 ac 0
vb164b b164b 0 -0.001 ac 1
* device x165 sky130_fd_pr__rf_nfet_g5v0d10v5_bM04W5p00 1.8 1.8 -0.9
x165d d165d g165d s165d b165d sky130_fd_pr__rf_nfet_g5v0d10v5_bM04W5p00 ad=0.707 pd=5.33 as=1.06 ps=7.995 l=0.50 m=4 nrd=24.267 nrs=16.178
vd165d d165d 0 1.8 ac 1
vg165d g165d 0 1.8 ac 0
vs165d s165d 0 0 ac 0
vb165d b165d 0 -0.9 ac 0
x165g d165g g165g s165g b165g sky130_fd_pr__rf_nfet_g5v0d10v5_bM04W5p00 ad=0.707 pd=5.33 as=1.06 ps=7.995 l=0.50 m=4 nrd=24.267 nrs=16.178
vd165g d165g 0 1.8 ac 0
vg165g g165g 0 1.8 ac 1
vs165g s165g 0 0 ac 0
vb165g b165g 0 -0.9 ac 0
x165s d165s g165s s165s b165s sky130_fd_pr__rf_nfet_g5v0d10v5_bM04W5p00 ad=0.707 pd=5.33 as=1.06 ps=7.995 l=0.50 m=4 nrd=24.267 nrs=16.178
vd165s d165s 0 1.8 ac 0
vg165s g165s 0 1.8 ac 0
vs165s s165s 0 0 ac 1
vb165s b165s 0 -0.9 ac 0
x165b d165b g165b s165b b165b sky130_fd_pr__rf_nfet_g5v0d10v5_bM04W5p00 ad=0.707 pd=5.33 as=1.06 ps=7.995 l=0.50 m=4 nrd=24.267 nrs=16.178
vd165b d165b 0 1.8 ac 0
vg165b g165b 0 1.8 ac 0
vs165b s165b 0 0 ac 0
vb165b b165b 0 -0.9 ac 1
* device x166 sky130_fd_pr__rf_nfet_g5v0d10v5_bM04W5p00 1.2 0.5 -0.001
x166d d166d g166d s166d b166d sky130_fd_pr__rf_nfet_g5v0d10v5_bM04W5p00 ad=0.707 pd=5.33 as=1.06 ps=7.995 l=0.50 m=4 nrd=24.267 nrs=16.178
vd166d d166d 0 1.2 ac 1
vg166d g166d 0 0.5 ac 0
vs166d s166d 0 0 ac 0
vb166d b166d 0 -0.001 ac 0
x166g d166g g166g s166g b166g sky130_fd_pr__rf_nfet_g5v0d10v5_bM04W5p00 ad=0.707 pd=5.33 as=1.06 ps=7.995 l=0.50 m=4 nrd=24.267 nrs=16.178
vd166g d166g 0 1.2 ac 0
vg166g g166g 0 0.5 ac 1
vs166g s166g 0 0 ac 0
vb166g b166g 0 -0.001 ac 0
x166s d166s g166s s166s b166s sky130_fd_pr__rf_nfet_g5v0d10v5_bM04W5p00 ad=0.707 pd=5.33 as=1.06 ps=7.995 l=0.50 m=4 nrd=24.267 nrs=16.178
vd166s d166s 0 1.2 ac 0
vg166s g166s 0 0.5 ac 0
vs166s s166s 0 0 ac 1
vb166s b166s 0 -0.001 ac 0
x166b d166b g166b s166b b166b sky130_fd_pr__rf_nfet_g5v0d10v5_bM04W5p00 ad=0.707 pd=5.33 as=1.06 ps=7.995 l=0.50 m=4 nrd=24.267 nrs=16.178
vd166b d166b 0 1.2 ac 0
vg166b g166b 0 0.5 ac 0
vs166b s166b 0 0 ac 0
vb166b b166b 0 -0.001 ac 1
* device x167 sky130_fd_pr__rf_nfet_g5v0d10v5_bM04W5p00 -0.6 1.2 -1
x167d d167d g167d s167d b167d sky130_fd_pr__rf_nfet_g5v0d10v5_bM04W5p00 ad=0.707 pd=5.33 as=1.06 ps=7.995 l=0.50 m=4 nrd=24.267 nrs=16.178
vd167d d167d 0 -0.6 ac 1
vg167d g167d 0 1.2 ac 0
vs167d s167d 0 0 ac 0
vb167d b167d 0 -1 ac 0
x167g d167g g167g s167g b167g sky130_fd_pr__rf_nfet_g5v0d10v5_bM04W5p00 ad=0.707 pd=5.33 as=1.06 ps=7.995 l=0.50 m=4 nrd=24.267 nrs=16.178
vd167g d167g 0 -0.6 ac 0
vg167g g167g 0 1.2 ac 1
vs167g s167g 0 0 ac 0
vb167g b167g 0 -1 ac 0
x167s d167s g167s s167s b167s sky130_fd_pr__rf_nfet_g5v0d10v5_bM04W5p00 ad=0.707 pd=5.33 as=1.06 ps=7.995 l=0.50 m=4 nrd=24.267 nrs=16.178
vd167s d167s 0 -0.6 ac 0
vg167s g167s 0 1.2 ac 0
vs167s s167s 0 0 ac 1
vb167s b167s 0 -1 ac 0
x167b d167b g167b s167b b167b sky130_fd_pr__rf_nfet_g5v0d10v5_bM04W5p00 ad=0.707 pd=5.33 as=1.06 ps=7.995 l=0.50 m=4 nrd=24.267 nrs=16.178
vd167b d167b 0 -0.6 ac 0
vg167b g167b 0 1.2 ac 0
vs167b s167b 0 0 ac 0
vb167b b167b 0 -1 ac 1
* device x168 sky130_fd_pr__rf_nfet_g5v0d10v5_bM04W5p00 -1.2 1.8 -1.5
x168d d168d g168d s168d b168d sky130_fd_pr__rf_nfet_g5v0d10v5_bM04W5p00 ad=0.707 pd=5.33 as=1.06 ps=7.995 l=0.50 m=4 nrd=24.267 nrs=16.178
vd168d d168d 0 -1.2 ac 1
vg168d g168d 0 1.8 ac 0
vs168d s168d 0 0 ac 0
vb168d b168d 0 -1.5 ac 0
x168g d168g g168g s168g b168g sky130_fd_pr__rf_nfet_g5v0d10v5_bM04W5p00 ad=0.707 pd=5.33 as=1.06 ps=7.995 l=0.50 m=4 nrd=24.267 nrs=16.178
vd168g d168g 0 -1.2 ac 0
vg168g g168g 0 1.8 ac 1
vs168g s168g 0 0 ac 0
vb168g b168g 0 -1.5 ac 0
x168s d168s g168s s168s b168s sky130_fd_pr__rf_nfet_g5v0d10v5_bM04W5p00 ad=0.707 pd=5.33 as=1.06 ps=7.995 l=0.50 m=4 nrd=24.267 nrs=16.178
vd168s d168s 0 -1.2 ac 0
vg168s g168s 0 1.8 ac 0
vs168s s168s 0 0 ac 1
vb168s b168s 0 -1.5 ac 0
x168b d168b g168b s168b b168b sky130_fd_pr__rf_nfet_g5v0d10v5_bM04W5p00 ad=0.707 pd=5.33 as=1.06 ps=7.995 l=0.50 m=4 nrd=24.267 nrs=16.178
vd168b d168b 0 -1.2 ac 0
vg168b g168b 0 1.8 ac 0
vs168b s168b 0 0 ac 0
vb168b b168b 0 -1.5 ac 1
* device x169 sky130_fd_pr__rf_nfet_g5v0d10v5_bM04W7p00 0.05 1.2 -0.001
x169d d169d g169d s169d b169d sky130_fd_pr__rf_nfet_g5v0d10v5_bM04W7p00 ad=0.993 pd=7.37 as=1.49 ps=11.055 l=0.50 m=4 nrd=17.33 nrs=11.56
vd169d d169d 0 0.05 ac 1
vg169d g169d 0 1.2 ac 0
vs169d s169d 0 0 ac 0
vb169d b169d 0 -0.001 ac 0
x169g d169g g169g s169g b169g sky130_fd_pr__rf_nfet_g5v0d10v5_bM04W7p00 ad=0.993 pd=7.37 as=1.49 ps=11.055 l=0.50 m=4 nrd=17.33 nrs=11.56
vd169g d169g 0 0.05 ac 0
vg169g g169g 0 1.2 ac 1
vs169g s169g 0 0 ac 0
vb169g b169g 0 -0.001 ac 0
x169s d169s g169s s169s b169s sky130_fd_pr__rf_nfet_g5v0d10v5_bM04W7p00 ad=0.993 pd=7.37 as=1.49 ps=11.055 l=0.50 m=4 nrd=17.33 nrs=11.56
vd169s d169s 0 0.05 ac 0
vg169s g169s 0 1.2 ac 0
vs169s s169s 0 0 ac 1
vb169s b169s 0 -0.001 ac 0
x169b d169b g169b s169b b169b sky130_fd_pr__rf_nfet_g5v0d10v5_bM04W7p00 ad=0.993 pd=7.37 as=1.49 ps=11.055 l=0.50 m=4 nrd=17.33 nrs=11.56
vd169b d169b 0 0.05 ac 0
vg169b g169b 0 1.2 ac 0
vs169b s169b 0 0 ac 0
vb169b b169b 0 -0.001 ac 1
* device x170 sky130_fd_pr__rf_nfet_g5v0d10v5_bM04W7p00 0.6 0.9 -0.5
x170d d170d g170d s170d b170d sky130_fd_pr__rf_nfet_g5v0d10v5_bM04W7p00 ad=0.993 pd=7.37 as=1.49 ps=11.055 l=0.50 m=4 nrd=17.33 nrs=11.56
vd170d d170d 0 0.6 ac 1
vg170d g170d 0 0.9 ac 0
vs170d s170d 0 0 ac 0
vb170d b170d 0 -0.5 ac 0
x170g d170g g170g s170g b170g sky130_fd_pr__rf_nfet_g5v0d10v5_bM04W7p00 ad=0.993 pd=7.37 as=1.49 ps=11.055 l=0.50 m=4 nrd=17.33 nrs=11.56
vd170g d170g 0 0.6 ac 0
vg170g g170g 0 0.9 ac 1
vs170g s170g 0 0 ac 0
vb170g b170g 0 -0.5 ac 0
x170s d170s g170s s170s b170s sky130_fd_pr__rf_nfet_g5v0d10v5_bM04W7p00 ad=0.993 pd=7.37 as=1.49 ps=11.055 l=0.50 m=4 nrd=17.33 nrs=11.56
vd170s d170s 0 0.6 ac 0
vg170s g170s 0 0.9 ac 0
vs170s s170s 0 0 ac 1
vb170s b170s 0 -0.5 ac 0
x170b d170b g170b s170b b170b sky130_fd_pr__rf_nfet_g5v0d10v5_bM04W7p00 ad=0.993 pd=7.37 as=1.49 ps=11.055 l=0.50 m=4 nrd=17.33 nrs=11.56
vd170b d170b 0 0.6 ac 0
vg170b g170b 0 0.9 ac 0
vs170b s170b 0 0 ac 0
vb170b b170b 0 -0.5 ac 1
* device x171 sky130_fd_pr__rf_nfet_g5v0d10v5_bM04W7p00 1.8 1.2 -0.001
x171d d171d g171d s171d b171d sky130_fd_pr__rf_nfet_g5v0d10v5_bM04W7p00 ad=0.993 pd=7.37 as=1.49 ps=11.055 l=0.50 m=4 nrd=17.33 nrs=11.56
vd171d d171d 0 1.8 ac 1
vg171d g171d 0 1.2 ac 0
vs171d s171d 0 0 ac 0
vb171d b171d 0 -0.001 ac 0
x171g d171g g171g s171g b171g sky130_fd_pr__rf_nfet_g5v0d10v5_bM04W7p00 ad=0.993 pd=7.37 as=1.49 ps=11.055 l=0.50 m=4 nrd=17.33 nrs=11.56
vd171g d171g 0 1.8 ac 0
vg171g g171g 0 1.2 ac 1
vs171g s171g 0 0 ac 0
vb171g b171g 0 -0.001 ac 0
x171s d171s g171s s171s b171s sky130_fd_pr__rf_nfet_g5v0d10v5_bM04W7p00 ad=0.993 pd=7.37 as=1.49 ps=11.055 l=0.50 m=4 nrd=17.33 nrs=11.56
vd171s d171s 0 1.8 ac 0
vg171s g171s 0 1.2 ac 0
vs171s s171s 0 0 ac 1
vb171s b171s 0 -0.001 ac 0
x171b d171b g171b s171b b171b sky130_fd_pr__rf_nfet_g5v0d10v5_bM04W7p00 ad=0.993 pd=7.37 as=1.49 ps=11.055 l=0.50 m=4 nrd=17.33 nrs=11.56
vd171b d171b 0 1.8 ac 0
vg171b g171b 0 1.2 ac 0
vs171b s171b 0 0 ac 0
vb171b b171b 0 -0.001 ac 1
* device x172 sky130_fd_pr__rf_nfet_g5v0d10v5_bM04W7p00 1.8 1.8 -0.9
x172d d172d g172d s172d b172d sky130_fd_pr__rf_nfet_g5v0d10v5_bM04W7p00 ad=0.993 pd=7.37 as=1.49 ps=11.055 l=0.50 m=4 nrd=17.33 nrs=11.56
vd172d d172d 0 1.8 ac 1
vg172d g172d 0 1.8 ac 0
vs172d s172d 0 0 ac 0
vb172d b172d 0 -0.9 ac 0
x172g d172g g172g s172g b172g sky130_fd_pr__rf_nfet_g5v0d10v5_bM04W7p00 ad=0.993 pd=7.37 as=1.49 ps=11.055 l=0.50 m=4 nrd=17.33 nrs=11.56
vd172g d172g 0 1.8 ac 0
vg172g g172g 0 1.8 ac 1
vs172g s172g 0 0 ac 0
vb172g b172g 0 -0.9 ac 0
x172s d172s g172s s172s b172s sky130_fd_pr__rf_nfet_g5v0d10v5_bM04W7p00 ad=0.993 pd=7.37 as=1.49 ps=11.055 l=0.50 m=4 nrd=17.33 nrs=11.56
vd172s d172s 0 1.8 ac 0
vg172s g172s 0 1.8 ac 0
vs172s s172s 0 0 ac 1
vb172s b172s 0 -0.9 ac 0
x172b d172b g172b s172b b172b sky130_fd_pr__rf_nfet_g5v0d10v5_bM04W7p00 ad=0.993 pd=7.37 as=1.49 ps=11.055 l=0.50 m=4 nrd=17.33 nrs=11.56
vd172b d172b 0 1.8 ac 0
vg172b g172b 0 1.8 ac 0
vs172b s172b 0 0 ac 0
vb172b b172b 0 -0.9 ac 1
* device x173 sky130_fd_pr__rf_nfet_g5v0d10v5_bM04W7p00 1.2 0.5 -0.001
x173d d173d g173d s173d b173d sky130_fd_pr__rf_nfet_g5v0d10v5_bM04W7p00 ad=0.993 pd=7.37 as=1.49 ps=11.055 l=0.50 m=4 nrd=17.33 nrs=11.56
vd173d d173d 0 1.2 ac 1
vg173d g173d 0 0.5 ac 0
vs173d s173d 0 0 ac 0
vb173d b173d 0 -0.001 ac 0
x173g d173g g173g s173g b173g sky130_fd_pr__rf_nfet_g5v0d10v5_bM04W7p00 ad=0.993 pd=7.37 as=1.49 ps=11.055 l=0.50 m=4 nrd=17.33 nrs=11.56
vd173g d173g 0 1.2 ac 0
vg173g g173g 0 0.5 ac 1
vs173g s173g 0 0 ac 0
vb173g b173g 0 -0.001 ac 0
x173s d173s g173s s173s b173s sky130_fd_pr__rf_nfet_g5v0d10v5_bM04W7p00 ad=0.993 pd=7.37 as=1.49 ps=11.055 l=0.50 m=4 nrd=17.33 nrs=11.56
vd173s d173s 0 1.2 ac 0
vg173s g173s 0 0.5 ac 0
vs173s s173s 0 0 ac 1
vb173s b173s 0 -0.001 ac 0
x173b d173b g173b s173b b173b sky130_fd_pr__rf_nfet_g5v0d10v5_bM04W7p00 ad=0.993 pd=7.37 as=1.49 ps=11.055 l=0.50 m=4 nrd=17.33 nrs=11.56
vd173b d173b 0 1.2 ac 0
vg173b g173b 0 0.5 ac 0
vs173b s173b 0 0 ac 0
vb173b b173b 0 -0.001 ac 1
* device x174 sky130_fd_pr__rf_nfet_g5v0d10v5_bM04W7p00 -0.6 1.2 -1
x174d d174d g174d s174d b174d sky130_fd_pr__rf_nfet_g5v0d10v5_bM04W7p00 ad=0.993 pd=7.37 as=1.49 ps=11.055 l=0.50 m=4 nrd=17.33 nrs=11.56
vd174d d174d 0 -0.6 ac 1
vg174d g174d 0 1.2 ac 0
vs174d s174d 0 0 ac 0
vb174d b174d 0 -1 ac 0
x174g d174g g174g s174g b174g sky130_fd_pr__rf_nfet_g5v0d10v5_bM04W7p00 ad=0.993 pd=7.37 as=1.49 ps=11.055 l=0.50 m=4 nrd=17.33 nrs=11.56
vd174g d174g 0 -0.6 ac 0
vg174g g174g 0 1.2 ac 1
vs174g s174g 0 0 ac 0
vb174g b174g 0 -1 ac 0
x174s d174s g174s s174s b174s sky130_fd_pr__rf_nfet_g5v0d10v5_bM04W7p00 ad=0.993 pd=7.37 as=1.49 ps=11.055 l=0.50 m=4 nrd=17.33 nrs=11.56
vd174s d174s 0 -0.6 ac 0
vg174s g174s 0 1.2 ac 0
vs174s s174s 0 0 ac 1
vb174s b174s 0 -1 ac 0
x174b d174b g174b s174b b174b sky130_fd_pr__rf_nfet_g5v0d10v5_bM04W7p00 ad=0.993 pd=7.37 as=1.49 ps=11.055 l=0.50 m=4 nrd=17.33 nrs=11.56
vd174b d174b 0 -0.6 ac 0
vg174b g174b 0 1.2 ac 0
vs174b s174b 0 0 ac 0
vb174b b174b 0 -1 ac 1
* device x175 sky130_fd_pr__rf_nfet_g5v0d10v5_bM04W7p00 -1.2 1.8 -1.5
x175d d175d g175d s175d b175d sky130_fd_pr__rf_nfet_g5v0d10v5_bM04W7p00 ad=0.993 pd=7.37 as=1.49 ps=11.055 l=0.50 m=4 nrd=17.33 nrs=11.56
vd175d d175d 0 -1.2 ac 1
vg175d g175d 0 1.8 ac 0
vs175d s175d 0 0 ac 0
vb175d b175d 0 -1.5 ac 0
x175g d175g g175g s175g b175g sky130_fd_pr__rf_nfet_g5v0d10v5_bM04W7p00 ad=0.993 pd=7.37 as=1.49 ps=11.055 l=0.50 m=4 nrd=17.33 nrs=11.56
vd175g d175g 0 -1.2 ac 0
vg175g g175g 0 1.8 ac 1
vs175g s175g 0 0 ac 0
vb175g b175g 0 -1.5 ac 0
x175s d175s g175s s175s b175s sky130_fd_pr__rf_nfet_g5v0d10v5_bM04W7p00 ad=0.993 pd=7.37 as=1.49 ps=11.055 l=0.50 m=4 nrd=17.33 nrs=11.56
vd175s d175s 0 -1.2 ac 0
vg175s g175s 0 1.8 ac 0
vs175s s175s 0 0 ac 1
vb175s b175s 0 -1.5 ac 0
x175b d175b g175b s175b b175b sky130_fd_pr__rf_nfet_g5v0d10v5_bM04W7p00 ad=0.993 pd=7.37 as=1.49 ps=11.055 l=0.50 m=4 nrd=17.33 nrs=11.56
vd175b d175b 0 -1.2 ac 0
vg175b g175b 0 1.8 ac 0
vs175b s175b 0 0 ac 0
vb175b b175b 0 -1.5 ac 1
* device x176 sky130_fd_pr__rf_nfet_g5v0d10v5_bM10W5p00 0.05 1.2 -0.001
x176d d176d g176d s176d b176d sky130_fd_pr__rf_nfet_g5v0d10v5_bM10W5p00 ad=0.707 pd=5.33 as=0.85 ps=6.396 l=0.50 m=10 nrd=24.27 nrs=20.22
vd176d d176d 0 0.05 ac 1
vg176d g176d 0 1.2 ac 0
vs176d s176d 0 0 ac 0
vb176d b176d 0 -0.001 ac 0
x176g d176g g176g s176g b176g sky130_fd_pr__rf_nfet_g5v0d10v5_bM10W5p00 ad=0.707 pd=5.33 as=0.85 ps=6.396 l=0.50 m=10 nrd=24.27 nrs=20.22
vd176g d176g 0 0.05 ac 0
vg176g g176g 0 1.2 ac 1
vs176g s176g 0 0 ac 0
vb176g b176g 0 -0.001 ac 0
x176s d176s g176s s176s b176s sky130_fd_pr__rf_nfet_g5v0d10v5_bM10W5p00 ad=0.707 pd=5.33 as=0.85 ps=6.396 l=0.50 m=10 nrd=24.27 nrs=20.22
vd176s d176s 0 0.05 ac 0
vg176s g176s 0 1.2 ac 0
vs176s s176s 0 0 ac 1
vb176s b176s 0 -0.001 ac 0
x176b d176b g176b s176b b176b sky130_fd_pr__rf_nfet_g5v0d10v5_bM10W5p00 ad=0.707 pd=5.33 as=0.85 ps=6.396 l=0.50 m=10 nrd=24.27 nrs=20.22
vd176b d176b 0 0.05 ac 0
vg176b g176b 0 1.2 ac 0
vs176b s176b 0 0 ac 0
vb176b b176b 0 -0.001 ac 1
* device x177 sky130_fd_pr__rf_nfet_g5v0d10v5_bM10W5p00 0.6 0.9 -0.5
x177d d177d g177d s177d b177d sky130_fd_pr__rf_nfet_g5v0d10v5_bM10W5p00 ad=0.707 pd=5.33 as=0.85 ps=6.396 l=0.50 m=10 nrd=24.27 nrs=20.22
vd177d d177d 0 0.6 ac 1
vg177d g177d 0 0.9 ac 0
vs177d s177d 0 0 ac 0
vb177d b177d 0 -0.5 ac 0
x177g d177g g177g s177g b177g sky130_fd_pr__rf_nfet_g5v0d10v5_bM10W5p00 ad=0.707 pd=5.33 as=0.85 ps=6.396 l=0.50 m=10 nrd=24.27 nrs=20.22
vd177g d177g 0 0.6 ac 0
vg177g g177g 0 0.9 ac 1
vs177g s177g 0 0 ac 0
vb177g b177g 0 -0.5 ac 0
x177s d177s g177s s177s b177s sky130_fd_pr__rf_nfet_g5v0d10v5_bM10W5p00 ad=0.707 pd=5.33 as=0.85 ps=6.396 l=0.50 m=10 nrd=24.27 nrs=20.22
vd177s d177s 0 0.6 ac 0
vg177s g177s 0 0.9 ac 0
vs177s s177s 0 0 ac 1
vb177s b177s 0 -0.5 ac 0
x177b d177b g177b s177b b177b sky130_fd_pr__rf_nfet_g5v0d10v5_bM10W5p00 ad=0.707 pd=5.33 as=0.85 ps=6.396 l=0.50 m=10 nrd=24.27 nrs=20.22
vd177b d177b 0 0.6 ac 0
vg177b g177b 0 0.9 ac 0
vs177b s177b 0 0 ac 0
vb177b b177b 0 -0.5 ac 1
* device x178 sky130_fd_pr__rf_nfet_g5v0d10v5_bM10W5p00 1.8 1.2 -0.001
x178d d178d g178d s178d b178d sky130_fd_pr__rf_nfet_g5v0d10v5_bM10W5p00 ad=0.707 pd=5.33 as=0.85 ps=6.396 l=0.50 m=10 nrd=24.27 nrs=20.22
vd178d d178d 0 1.8 ac 1
vg178d g178d 0 1.2 ac 0
vs178d s178d 0 0 ac 0
vb178d b178d 0 -0.001 ac 0
x178g d178g g178g s178g b178g sky130_fd_pr__rf_nfet_g5v0d10v5_bM10W5p00 ad=0.707 pd=5.33 as=0.85 ps=6.396 l=0.50 m=10 nrd=24.27 nrs=20.22
vd178g d178g 0 1.8 ac 0
vg178g g178g 0 1.2 ac 1
vs178g s178g 0 0 ac 0
vb178g b178g 0 -0.001 ac 0
x178s d178s g178s s178s b178s sky130_fd_pr__rf_nfet_g5v0d10v5_bM10W5p00 ad=0.707 pd=5.33 as=0.85 ps=6.396 l=0.50 m=10 nrd=24.27 nrs=20.22
vd178s d178s 0 1.8 ac 0
vg178s g178s 0 1.2 ac 0
vs178s s178s 0 0 ac 1
vb178s b178s 0 -0.001 ac 0
x178b d178b g178b s178b b178b sky130_fd_pr__rf_nfet_g5v0d10v5_bM10W5p00 ad=0.707 pd=5.33 as=0.85 ps=6.396 l=0.50 m=10 nrd=24.27 nrs=20.22
vd178b d178b 0 1.8 ac 0
vg178b g178b 0 1.2 ac 0
vs178b s178b 0 0 ac 0
vb178b b178b 0 -0.001 ac 1
* device x179 sky130_fd_pr__rf_nfet_g5v0d10v5_bM10W5p00 1.8 1.8 -0.9
x179d d179d g179d s179d b179d sky130_fd_pr__rf_nfet_g5v0d10v5_bM10W5p00 ad=0.707 pd=5.33 as=0.85 ps=6.396 l=0.50 m=10 nrd=24.27 nrs=20.22
vd179d d179d 0 1.8 ac 1
vg179d g179d 0 1.8 ac 0
vs179d s179d 0 0 ac 0
vb179d b179d 0 -0.9 ac 0
x179g d179g g179g s179g b179g sky130_fd_pr__rf_nfet_g5v0d10v5_bM10W5p00 ad=0.707 pd=5.33 as=0.85 ps=6.396 l=0.50 m=10 nrd=24.27 nrs=20.22
vd179g d179g 0 1.8 ac 0
vg179g g179g 0 1.8 ac 1
vs179g s179g 0 0 ac 0
vb179g b179g 0 -0.9 ac 0
x179s d179s g179s s179s b179s sky130_fd_pr__rf_nfet_g5v0d10v5_bM10W5p00 ad=0.707 pd=5.33 as=0.85 ps=6.396 l=0.50 m=10 nrd=24.27 nrs=20.22
vd179s d179s 0 1.8 ac 0
vg179s g179s 0 1.8 ac 0
vs179s s179s 0 0 ac 1
vb179s b179s 0 -0.9 ac 0
x179b d179b g179b s179b b179b sky130_fd_pr__rf_nfet_g5v0d10v5_bM10W5p00 ad=0.707 pd=5.33 as=0.85 ps=6.396 l=0.50 m=10 nrd=24.27 nrs=20.22
vd179b d179b 0 1.8 ac 0
vg179b g179b 0 1.8 ac 0
vs179b s179b 0 0 ac 0
vb179b b179b 0 -0.9 ac 1
* device x180 sky130_fd_pr__rf_nfet_g5v0d10v5_bM10W5p00 1.2 0.5 -0.001
x180d d180d g180d s180d b180d sky130_fd_pr__rf_nfet_g5v0d10v5_bM10W5p00 ad=0.707 pd=5.33 as=0.85 ps=6.396 l=0.50 m=10 nrd=24.27 nrs=20.22
vd180d d180d 0 1.2 ac 1
vg180d g180d 0 0.5 ac 0
vs180d s180d 0 0 ac 0
vb180d b180d 0 -0.001 ac 0
x180g d180g g180g s180g b180g sky130_fd_pr__rf_nfet_g5v0d10v5_bM10W5p00 ad=0.707 pd=5.33 as=0.85 ps=6.396 l=0.50 m=10 nrd=24.27 nrs=20.22
vd180g d180g 0 1.2 ac 0
vg180g g180g 0 0.5 ac 1
vs180g s180g 0 0 ac 0
vb180g b180g 0 -0.001 ac 0
x180s d180s g180s s180s b180s sky130_fd_pr__rf_nfet_g5v0d10v5_bM10W5p00 ad=0.707 pd=5.33 as=0.85 ps=6.396 l=0.50 m=10 nrd=24.27 nrs=20.22
vd180s d180s 0 1.2 ac 0
vg180s g180s 0 0.5 ac 0
vs180s s180s 0 0 ac 1
vb180s b180s 0 -0.001 ac 0
x180b d180b g180b s180b b180b sky130_fd_pr__rf_nfet_g5v0d10v5_bM10W5p00 ad=0.707 pd=5.33 as=0.85 ps=6.396 l=0.50 m=10 nrd=24.27 nrs=20.22
vd180b d180b 0 1.2 ac 0
vg180b g180b 0 0.5 ac 0
vs180b s180b 0 0 ac 0
vb180b b180b 0 -0.001 ac 1
* device x181 sky130_fd_pr__rf_nfet_g5v0d10v5_bM10W5p00 -0.6 1.2 -1
x181d d181d g181d s181d b181d sky130_fd_pr__rf_nfet_g5v0d10v5_bM10W5p00 ad=0.707 pd=5.33 as=0.85 ps=6.396 l=0.50 m=10 nrd=24.27 nrs=20.22
vd181d d181d 0 -0.6 ac 1
vg181d g181d 0 1.2 ac 0
vs181d s181d 0 0 ac 0
vb181d b181d 0 -1 ac 0
x181g d181g g181g s181g b181g sky130_fd_pr__rf_nfet_g5v0d10v5_bM10W5p00 ad=0.707 pd=5.33 as=0.85 ps=6.396 l=0.50 m=10 nrd=24.27 nrs=20.22
vd181g d181g 0 -0.6 ac 0
vg181g g181g 0 1.2 ac 1
vs181g s181g 0 0 ac 0
vb181g b181g 0 -1 ac 0
x181s d181s g181s s181s b181s sky130_fd_pr__rf_nfet_g5v0d10v5_bM10W5p00 ad=0.707 pd=5.33 as=0.85 ps=6.396 l=0.50 m=10 nrd=24.27 nrs=20.22
vd181s d181s 0 -0.6 ac 0
vg181s g181s 0 1.2 ac 0
vs181s s181s 0 0 ac 1
vb181s b181s 0 -1 ac 0
x181b d181b g181b s181b b181b sky130_fd_pr__rf_nfet_g5v0d10v5_bM10W5p00 ad=0.707 pd=5.33 as=0.85 ps=6.396 l=0.50 m=10 nrd=24.27 nrs=20.22
vd181b d181b 0 -0.6 ac 0
vg181b g181b 0 1.2 ac 0
vs181b s181b 0 0 ac 0
vb181b b181b 0 -1 ac 1
* device x182 sky130_fd_pr__rf_nfet_g5v0d10v5_bM10W5p00 -1.2 1.8 -1.5
x182d d182d g182d s182d b182d sky130_fd_pr__rf_nfet_g5v0d10v5_bM10W5p00 ad=0.707 pd=5.33 as=0.85 ps=6.396 l=0.50 m=10 nrd=24.27 nrs=20.22
vd182d d182d 0 -1.2 ac 1
vg182d g182d 0 1.8 ac 0
vs182d s182d 0 0 ac 0
vb182d b182d 0 -1.5 ac 0
x182g d182g g182g s182g b182g sky130_fd_pr__rf_nfet_g5v0d10v5_bM10W5p00 ad=0.707 pd=5.33 as=0.85 ps=6.396 l=0.50 m=10 nrd=24.27 nrs=20.22
vd182g d182g 0 -1.2 ac 0
vg182g g182g 0 1.8 ac 1
vs182g s182g 0 0 ac 0
vb182g b182g 0 -1.5 ac 0
x182s d182s g182s s182s b182s sky130_fd_pr__rf_nfet_g5v0d10v5_bM10W5p00 ad=0.707 pd=5.33 as=0.85 ps=6.396 l=0.50 m=10 nrd=24.27 nrs=20.22
vd182s d182s 0 -1.2 ac 0
vg182s g182s 0 1.8 ac 0
vs182s s182s 0 0 ac 1
vb182s b182s 0 -1.5 ac 0
x182b d182b g182b s182b b182b sky130_fd_pr__rf_nfet_g5v0d10v5_bM10W5p00 ad=0.707 pd=5.33 as=0.85 ps=6.396 l=0.50 m=10 nrd=24.27 nrs=20.22
vd182b d182b 0 -1.2 ac 0
vg182b g182b 0 1.8 ac 0
vs182b s182b 0 0 ac 0
vb182b b182b 0 -1.5 ac 1
* device x183 sky130_fd_pr__rf_nfet_g5v0d10v5_bM10W7p00 0.05 1.2 -0.001
x183d d183d g183d s183d b183d sky130_fd_pr__rf_nfet_g5v0d10v5_bM10W7p00 ad=0.993 pd=7.37 as=1.19 ps=8.844 l=0.50 m=10 nrd=17.33 nrs=14.44
vd183d d183d 0 0.05 ac 1
vg183d g183d 0 1.2 ac 0
vs183d s183d 0 0 ac 0
vb183d b183d 0 -0.001 ac 0
x183g d183g g183g s183g b183g sky130_fd_pr__rf_nfet_g5v0d10v5_bM10W7p00 ad=0.993 pd=7.37 as=1.19 ps=8.844 l=0.50 m=10 nrd=17.33 nrs=14.44
vd183g d183g 0 0.05 ac 0
vg183g g183g 0 1.2 ac 1
vs183g s183g 0 0 ac 0
vb183g b183g 0 -0.001 ac 0
x183s d183s g183s s183s b183s sky130_fd_pr__rf_nfet_g5v0d10v5_bM10W7p00 ad=0.993 pd=7.37 as=1.19 ps=8.844 l=0.50 m=10 nrd=17.33 nrs=14.44
vd183s d183s 0 0.05 ac 0
vg183s g183s 0 1.2 ac 0
vs183s s183s 0 0 ac 1
vb183s b183s 0 -0.001 ac 0
x183b d183b g183b s183b b183b sky130_fd_pr__rf_nfet_g5v0d10v5_bM10W7p00 ad=0.993 pd=7.37 as=1.19 ps=8.844 l=0.50 m=10 nrd=17.33 nrs=14.44
vd183b d183b 0 0.05 ac 0
vg183b g183b 0 1.2 ac 0
vs183b s183b 0 0 ac 0
vb183b b183b 0 -0.001 ac 1
* device x184 sky130_fd_pr__rf_nfet_g5v0d10v5_bM10W7p00 0.6 0.9 -0.5
x184d d184d g184d s184d b184d sky130_fd_pr__rf_nfet_g5v0d10v5_bM10W7p00 ad=0.993 pd=7.37 as=1.19 ps=8.844 l=0.50 m=10 nrd=17.33 nrs=14.44
vd184d d184d 0 0.6 ac 1
vg184d g184d 0 0.9 ac 0
vs184d s184d 0 0 ac 0
vb184d b184d 0 -0.5 ac 0
x184g d184g g184g s184g b184g sky130_fd_pr__rf_nfet_g5v0d10v5_bM10W7p00 ad=0.993 pd=7.37 as=1.19 ps=8.844 l=0.50 m=10 nrd=17.33 nrs=14.44
vd184g d184g 0 0.6 ac 0
vg184g g184g 0 0.9 ac 1
vs184g s184g 0 0 ac 0
vb184g b184g 0 -0.5 ac 0
x184s d184s g184s s184s b184s sky130_fd_pr__rf_nfet_g5v0d10v5_bM10W7p00 ad=0.993 pd=7.37 as=1.19 ps=8.844 l=0.50 m=10 nrd=17.33 nrs=14.44
vd184s d184s 0 0.6 ac 0
vg184s g184s 0 0.9 ac 0
vs184s s184s 0 0 ac 1
vb184s b184s 0 -0.5 ac 0
x184b d184b g184b s184b b184b sky130_fd_pr__rf_nfet_g5v0d10v5_bM10W7p00 ad=0.993 pd=7.37 as=1.19 ps=8.844 l=0.50 m=10 nrd=17.33 nrs=14.44
vd184b d184b 0 0.6 ac 0
vg184b g184b 0 0.9 ac 0
vs184b s184b 0 0 ac 0
vb184b b184b 0 -0.5 ac 1
* device x185 sky130_fd_pr__rf_nfet_g5v0d10v5_bM10W7p00 1.8 1.2 -0.001
x185d d185d g185d s185d b185d sky130_fd_pr__rf_nfet_g5v0d10v5_bM10W7p00 ad=0.993 pd=7.37 as=1.19 ps=8.844 l=0.50 m=10 nrd=17.33 nrs=14.44
vd185d d185d 0 1.8 ac 1
vg185d g185d 0 1.2 ac 0
vs185d s185d 0 0 ac 0
vb185d b185d 0 -0.001 ac 0
x185g d185g g185g s185g b185g sky130_fd_pr__rf_nfet_g5v0d10v5_bM10W7p00 ad=0.993 pd=7.37 as=1.19 ps=8.844 l=0.50 m=10 nrd=17.33 nrs=14.44
vd185g d185g 0 1.8 ac 0
vg185g g185g 0 1.2 ac 1
vs185g s185g 0 0 ac 0
vb185g b185g 0 -0.001 ac 0
x185s d185s g185s s185s b185s sky130_fd_pr__rf_nfet_g5v0d10v5_bM10W7p00 ad=0.993 pd=7.37 as=1.19 ps=8.844 l=0.50 m=10 nrd=17.33 nrs=14.44
vd185s d185s 0 1.8 ac 0
vg185s g185s 0 1.2 ac 0
vs185s s185s 0 0 ac 1
vb185s b185s 0 -0.001 ac 0
x185b d185b g185b s185b b185b sky130_fd_pr__rf_nfet_g5v0d10v5_bM10W7p00 ad=0.993 pd=7.37 as=1.19 ps=8.844 l=0.50 m=10 nrd=17.33 nrs=14.44
vd185b d185b 0 1.8 ac 0
vg185b g185b 0 1.2 ac 0
vs185b s185b 0 0 ac 0
vb185b b185b 0 -0.001 ac 1
* device x186 sky130_fd_pr__rf_nfet_g5v0d10v5_bM10W7p00 1.8 1.8 -0.9
x186d d186d g186d s186d b186d sky130_fd_pr__rf_nfet_g5v0d10v5_bM10W7p00 ad=0.993 pd=7.37 as=1.19 ps=8.844 l=0.50 m=10 nrd=17.33 nrs=14.44
vd186d d186d 0 1.8 ac 1
vg186d g186d 0 1.8 ac 0
vs186d s186d 0 0 ac 0
vb186d b186d 0 -0.9 ac 0
x186g d186g g186g s186g b186g sky130_fd_pr__rf_nfet_g5v0d10v5_bM10W7p00 ad=0.993 pd=7.37 as=1.19 ps=8.844 l=0.50 m=10 nrd=17.33 nrs=14.44
vd186g d186g 0 1.8 ac 0
vg186g g186g 0 1.8 ac 1
vs186g s186g 0 0 ac 0
vb186g b186g 0 -0.9 ac 0
x186s d186s g186s s186s b186s sky130_fd_pr__rf_nfet_g5v0d10v5_bM10W7p00 ad=0.993 pd=7.37 as=1.19 ps=8.844 l=0.50 m=10 nrd=17.33 nrs=14.44
vd186s d186s 0 1.8 ac 0
vg186s g186s 0 1.8 ac 0
vs186s s186s 0 0 ac 1
vb186s b186s 0 -0.9 ac 0
x186b d186b g186b s186b b186b sky130_fd_pr__rf_nfet_g5v0d10v5_bM10W7p00 ad=0.993 pd=7.37 as=1.19 ps=8.844 l=0.50 m=10 nrd=17.33 nrs=14.44
vd186b d186b 0 1.8 ac 0
vg186b g186b 0 1.8 ac 0
vs186b s186b 0 0 ac 0
vb186b b186b 0 -0.9 ac 1
* device x187 sky130_fd_pr__rf_nfet_g5v0d10v5_bM10W7p00 1.2 0.5 -0.001
x187d d187d g187d s187d b187d sky130_fd_pr__rf_nfet_g5v0d10v5_bM10W7p00 ad=0.993 pd=7.37 as=1.19 ps=8.844 l=0.50 m=10 nrd=17.33 nrs=14.44
vd187d d187d 0 1.2 ac 1
vg187d g187d 0 0.5 ac 0
vs187d s187d 0 0 ac 0
vb187d b187d 0 -0.001 ac 0
x187g d187g g187g s187g b187g sky130_fd_pr__rf_nfet_g5v0d10v5_bM10W7p00 ad=0.993 pd=7.37 as=1.19 ps=8.844 l=0.50 m=10 nrd=17.33 nrs=14.44
vd187g d187g 0 1.2 ac 0
vg187g g187g 0 0.5 ac 1
vs187g s187g 0 0 ac 0
vb187g b187g 0 -0.001 ac 0
x187s d187s g187s s187s b187s sky130_fd_pr__rf_nfet_g5v0d10v5_bM10W7p00 ad=0.993 pd=7.37 as=1.19 ps=8.844 l=0.50 m=10 nrd=17.33 nrs=14.44
vd187s d187s 0 1.2 ac 0
vg187s g187s 0 0.5 ac 0
vs187s s187s 0 0 ac 1
vb187s b187s 0 -0.001 ac 0
x187b d187b g187b s187b b187b sky130_fd_pr__rf_nfet_g5v0d10v5_bM10W7p00 ad=0.993 pd=7.37 as=1.19 ps=8.844 l=0.50 m=10 nrd=17.33 nrs=14.44
vd187b d187b 0 1.2 ac 0
vg187b g187b 0 0.5 ac 0
vs187b s187b 0 0 ac 0
vb187b b187b 0 -0.001 ac 1
* device x188 sky130_fd_pr__rf_nfet_g5v0d10v5_bM10W7p00 -0.6 1.2 -1
x188d d188d g188d s188d b188d sky130_fd_pr__rf_nfet_g5v0d10v5_bM10W7p00 ad=0.993 pd=7.37 as=1.19 ps=8.844 l=0.50 m=10 nrd=17.33 nrs=14.44
vd188d d188d 0 -0.6 ac 1
vg188d g188d 0 1.2 ac 0
vs188d s188d 0 0 ac 0
vb188d b188d 0 -1 ac 0
x188g d188g g188g s188g b188g sky130_fd_pr__rf_nfet_g5v0d10v5_bM10W7p00 ad=0.993 pd=7.37 as=1.19 ps=8.844 l=0.50 m=10 nrd=17.33 nrs=14.44
vd188g d188g 0 -0.6 ac 0
vg188g g188g 0 1.2 ac 1
vs188g s188g 0 0 ac 0
vb188g b188g 0 -1 ac 0
x188s d188s g188s s188s b188s sky130_fd_pr__rf_nfet_g5v0d10v5_bM10W7p00 ad=0.993 pd=7.37 as=1.19 ps=8.844 l=0.50 m=10 nrd=17.33 nrs=14.44
vd188s d188s 0 -0.6 ac 0
vg188s g188s 0 1.2 ac 0
vs188s s188s 0 0 ac 1
vb188s b188s 0 -1 ac 0
x188b d188b g188b s188b b188b sky130_fd_pr__rf_nfet_g5v0d10v5_bM10W7p00 ad=0.993 pd=7.37 as=1.19 ps=8.844 l=0.50 m=10 nrd=17.33 nrs=14.44
vd188b d188b 0 -0.6 ac 0
vg188b g188b 0 1.2 ac 0
vs188b s188b 0 0 ac 0
vb188b b188b 0 -1 ac 1
* device x189 sky130_fd_pr__rf_nfet_g5v0d10v5_bM10W7p00 -1.2 1.8 -1.5
x189d d189d g189d s189d b189d sky130_fd_pr__rf_nfet_g5v0d10v5_bM10W7p00 ad=0.993 pd=7.37 as=1.19 ps=8.844 l=0.50 m=10 nrd=17.33 nrs=14.44
vd189d d189d 0 -1.2 ac 1
vg189d g189d 0 1.8 ac 0
vs189d s189d 0 0 ac 0
vb189d b189d 0 -1.5 ac 0
x189g d189g g189g s189g b189g sky130_fd_pr__rf_nfet_g5v0d10v5_bM10W7p00 ad=0.993 pd=7.37 as=1.19 ps=8.844 l=0.50 m=10 nrd=17.33 nrs=14.44
vd189g d189g 0 -1.2 ac 0
vg189g g189g 0 1.8 ac 1
vs189g s189g 0 0 ac 0
vb189g b189g 0 -1.5 ac 0
x189s d189s g189s s189s b189s sky130_fd_pr__rf_nfet_g5v0d10v5_bM10W7p00 ad=0.993 pd=7.37 as=1.19 ps=8.844 l=0.50 m=10 nrd=17.33 nrs=14.44
vd189s d189s 0 -1.2 ac 0
vg189s g189s 0 1.8 ac 0
vs189s s189s 0 0 ac 1
vb189s b189s 0 -1.5 ac 0
x189b d189b g189b s189b b189b sky130_fd_pr__rf_nfet_g5v0d10v5_bM10W7p00 ad=0.993 pd=7.37 as=1.19 ps=8.844 l=0.50 m=10 nrd=17.33 nrs=14.44
vd189b d189b 0 -1.2 ac 0
vg189b g189b 0 1.8 ac 0
vs189b s189b 0 0 ac 0
vb189b b189b 0 -1.5 ac 1
* device x190 sky130_fd_pr__rf_pfet_01v8_bM02W3p00 -0.05 -1.2 0.001
x190d d190d g190d s190d b190d sky130_fd_pr__rf_pfet_01v8_bM02W3p00 ad=0.421 pd=3.29 as=0.843 ps=6.58 l=0.15 m=2 nrd=133.33 nrs=66.67
vd190d d190d 0 -0.05 ac 1
vg190d g190d 0 -1.2 ac 0
vs190d s190d 0 0 ac 0
vb190d b190d 0 0.001 ac 0
x190g d190g g190g s190g b190g sky130_fd_pr__rf_pfet_01v8_bM02W3p00 ad=0.421 pd=3.29 as=0.843 ps=6.58 l=0.15 m=2 nrd=133.33 nrs=66.67
vd190g d190g 0 -0.05 ac 0
vg190g g190g 0 -1.2 ac 1
vs190g s190g 0 0 ac 0
vb190g b190g 0 0.001 ac 0
x190s d190s g190s s190s b190s sky130_fd_pr__rf_pfet_01v8_bM02W3p00 ad=0.421 pd=3.29 as=0.843 ps=6.58 l=0.15 m=2 nrd=133.33 nrs=66.67
vd190s d190s 0 -0.05 ac 0
vg190s g190s 0 -1.2 ac 0
vs190s s190s 0 0 ac 1
vb190s b190s 0 0.001 ac 0
x190b d190b g190b s190b b190b sky130_fd_pr__rf_pfet_01v8_bM02W3p00 ad=0.421 pd=3.29 as=0.843 ps=6.58 l=0.15 m=2 nrd=133.33 nrs=66.67
vd190b d190b 0 -0.05 ac 0
vg190b g190b 0 -1.2 ac 0
vs190b s190b 0 0 ac 0
vb190b b190b 0 0.001 ac 1
* device x191 sky130_fd_pr__rf_pfet_01v8_bM02W3p00 -0.6 -0.9 0.5
x191d d191d g191d s191d b191d sky130_fd_pr__rf_pfet_01v8_bM02W3p00 ad=0.421 pd=3.29 as=0.843 ps=6.58 l=0.15 m=2 nrd=133.33 nrs=66.67
vd191d d191d 0 -0.6 ac 1
vg191d g191d 0 -0.9 ac 0
vs191d s191d 0 0 ac 0
vb191d b191d 0 0.5 ac 0
x191g d191g g191g s191g b191g sky130_fd_pr__rf_pfet_01v8_bM02W3p00 ad=0.421 pd=3.29 as=0.843 ps=6.58 l=0.15 m=2 nrd=133.33 nrs=66.67
vd191g d191g 0 -0.6 ac 0
vg191g g191g 0 -0.9 ac 1
vs191g s191g 0 0 ac 0
vb191g b191g 0 0.5 ac 0
x191s d191s g191s s191s b191s sky130_fd_pr__rf_pfet_01v8_bM02W3p00 ad=0.421 pd=3.29 as=0.843 ps=6.58 l=0.15 m=2 nrd=133.33 nrs=66.67
vd191s d191s 0 -0.6 ac 0
vg191s g191s 0 -0.9 ac 0
vs191s s191s 0 0 ac 1
vb191s b191s 0 0.5 ac 0
x191b d191b g191b s191b b191b sky130_fd_pr__rf_pfet_01v8_bM02W3p00 ad=0.421 pd=3.29 as=0.843 ps=6.58 l=0.15 m=2 nrd=133.33 nrs=66.67
vd191b d191b 0 -0.6 ac 0
vg191b g191b 0 -0.9 ac 0
vs191b s191b 0 0 ac 0
vb191b b191b 0 0.5 ac 1
* device x192 sky130_fd_pr__rf_pfet_01v8_bM02W3p00 -1.8 -1.2 0.001
x192d d192d g192d s192d b192d sky130_fd_pr__rf_pfet_01v8_bM02W3p00 ad=0.421 pd=3.29 as=0.843 ps=6.58 l=0.15 m=2 nrd=133.33 nrs=66.67
vd192d d192d 0 -1.8 ac 1
vg192d g192d 0 -1.2 ac 0
vs192d s192d 0 0 ac 0
vb192d b192d 0 0.001 ac 0
x192g d192g g192g s192g b192g sky130_fd_pr__rf_pfet_01v8_bM02W3p00 ad=0.421 pd=3.29 as=0.843 ps=6.58 l=0.15 m=2 nrd=133.33 nrs=66.67
vd192g d192g 0 -1.8 ac 0
vg192g g192g 0 -1.2 ac 1
vs192g s192g 0 0 ac 0
vb192g b192g 0 0.001 ac 0
x192s d192s g192s s192s b192s sky130_fd_pr__rf_pfet_01v8_bM02W3p00 ad=0.421 pd=3.29 as=0.843 ps=6.58 l=0.15 m=2 nrd=133.33 nrs=66.67
vd192s d192s 0 -1.8 ac 0
vg192s g192s 0 -1.2 ac 0
vs192s s192s 0 0 ac 1
vb192s b192s 0 0.001 ac 0
x192b d192b g192b s192b b192b sky130_fd_pr__rf_pfet_01v8_bM02W3p00 ad=0.421 pd=3.29 as=0.843 ps=6.58 l=0.15 m=2 nrd=133.33 nrs=66.67
vd192b d192b 0 -1.8 ac 0
vg192b g192b 0 -1.2 ac 0
vs192b s192b 0 0 ac 0
vb192b b192b 0 0.001 ac 1
* device x193 sky130_fd_pr__rf_pfet_01v8_bM02W3p00 -1.8 -1.8 0.9
x193d d193d g193d s193d b193d sky130_fd_pr__rf_pfet_01v8_bM02W3p00 ad=0.421 pd=3.29 as=0.843 ps=6.58 l=0.15 m=2 nrd=133.33 nrs=66.67
vd193d d193d 0 -1.8 ac 1
vg193d g193d 0 -1.8 ac 0
vs193d s193d 0 0 ac 0
vb193d b193d 0 0.9 ac 0
x193g d193g g193g s193g b193g sky130_fd_pr__rf_pfet_01v8_bM02W3p00 ad=0.421 pd=3.29 as=0.843 ps=6.58 l=0.15 m=2 nrd=133.33 nrs=66.67
vd193g d193g 0 -1.8 ac 0
vg193g g193g 0 -1.8 ac 1
vs193g s193g 0 0 ac 0
vb193g b193g 0 0.9 ac 0
x193s d193s g193s s193s b193s sky130_fd_pr__rf_pfet_01v8_bM02W3p00 ad=0.421 pd=3.29 as=0.843 ps=6.58 l=0.15 m=2 nrd=133.33 nrs=66.67
vd193s d193s 0 -1.8 ac 0
vg193s g193s 0 -1.8 ac 0
vs193s s193s 0 0 ac 1
vb193s b193s 0 0.9 ac 0
x193b d193b g193b s193b b193b sky130_fd_pr__rf_pfet_01v8_bM02W3p00 ad=0.421 pd=3.29 as=0.843 ps=6.58 l=0.15 m=2 nrd=133.33 nrs=66.67
vd193b d193b 0 -1.8 ac 0
vg193b g193b 0 -1.8 ac 0
vs193b s193b 0 0 ac 0
vb193b b193b 0 0.9 ac 1
* device x194 sky130_fd_pr__rf_pfet_01v8_bM02W3p00 -1.2 -0.5 0.001
x194d d194d g194d s194d b194d sky130_fd_pr__rf_pfet_01v8_bM02W3p00 ad=0.421 pd=3.29 as=0.843 ps=6.58 l=0.15 m=2 nrd=133.33 nrs=66.67
vd194d d194d 0 -1.2 ac 1
vg194d g194d 0 -0.5 ac 0
vs194d s194d 0 0 ac 0
vb194d b194d 0 0.001 ac 0
x194g d194g g194g s194g b194g sky130_fd_pr__rf_pfet_01v8_bM02W3p00 ad=0.421 pd=3.29 as=0.843 ps=6.58 l=0.15 m=2 nrd=133.33 nrs=66.67
vd194g d194g 0 -1.2 ac 0
vg194g g194g 0 -0.5 ac 1
vs194g s194g 0 0 ac 0
vb194g b194g 0 0.001 ac 0
x194s d194s g194s s194s b194s sky130_fd_pr__rf_pfet_01v8_bM02W3p00 ad=0.421 pd=3.29 as=0.843 ps=6.58 l=0.15 m=2 nrd=133.33 nrs=66.67
vd194s d194s 0 -1.2 ac 0
vg194s g194s 0 -0.5 ac 0
vs194s s194s 0 0 ac 1
vb194s b194s 0 0.001 ac 0
x194b d194b g194b s194b b194b sky130_fd_pr__rf_pfet_01v8_bM02W3p00 ad=0.421 pd=3.29 as=0.843 ps=6.58 l=0.15 m=2 nrd=133.33 nrs=66.67
vd194b d194b 0 -1.2 ac 0
vg194b g194b 0 -0.5 ac 0
vs194b s194b 0 0 ac 0
vb194b b194b 0 0.001 ac 1
* device x195 sky130_fd_pr__rf_pfet_01v8_bM02W3p00 0.6 -1.2 1
x195d d195d g195d s195d b195d sky130_fd_pr__rf_pfet_01v8_bM02W3p00 ad=0.421 pd=3.29 as=0.843 ps=6.58 l=0.15 m=2 nrd=133.33 nrs=66.67
vd195d d195d 0 0.6 ac 1
vg195d g195d 0 -1.2 ac 0
vs195d s195d 0 0 ac 0
vb195d b195d 0 1 ac 0
x195g d195g g195g s195g b195g sky130_fd_pr__rf_pfet_01v8_bM02W3p00 ad=0.421 pd=3.29 as=0.843 ps=6.58 l=0.15 m=2 nrd=133.33 nrs=66.67
vd195g d195g 0 0.6 ac 0
vg195g g195g 0 -1.2 ac 1
vs195g s195g 0 0 ac 0
vb195g b195g 0 1 ac 0
x195s d195s g195s s195s b195s sky130_fd_pr__rf_pfet_01v8_bM02W3p00 ad=0.421 pd=3.29 as=0.843 ps=6.58 l=0.15 m=2 nrd=133.33 nrs=66.67
vd195s d195s 0 0.6 ac 0
vg195s g195s 0 -1.2 ac 0
vs195s s195s 0 0 ac 1
vb195s b195s 0 1 ac 0
x195b d195b g195b s195b b195b sky130_fd_pr__rf_pfet_01v8_bM02W3p00 ad=0.421 pd=3.29 as=0.843 ps=6.58 l=0.15 m=2 nrd=133.33 nrs=66.67
vd195b d195b 0 0.6 ac 0
vg195b g195b 0 -1.2 ac 0
vs195b s195b 0 0 ac 0
vb195b b195b 0 1 ac 1
* device x196 sky130_fd_pr__rf_pfet_01v8_bM02W3p00 1.2 -1.8 1.5
x196d d196d g196d s196d b196d sky130_fd_pr__rf_pfet_01v8_bM02W3p00 ad=0.421 pd=3.29 as=0.843 ps=6.58 l=0.15 m=2 nrd=133.33 nrs=66.67
vd196d d196d 0 1.2 ac 1
vg196d g196d 0 -1.8 ac 0
vs196d s196d 0 0 ac 0
vb196d b196d 0 1.5 ac 0
x196g d196g g196g s196g b196g sky130_fd_pr__rf_pfet_01v8_bM02W3p00 ad=0.421 pd=3.29 as=0.843 ps=6.58 l=0.15 m=2 nrd=133.33 nrs=66.67
vd196g d196g 0 1.2 ac 0
vg196g g196g 0 -1.8 ac 1
vs196g s196g 0 0 ac 0
vb196g b196g 0 1.5 ac 0
x196s d196s g196s s196s b196s sky130_fd_pr__rf_pfet_01v8_bM02W3p00 ad=0.421 pd=3.29 as=0.843 ps=6.58 l=0.15 m=2 nrd=133.33 nrs=66.67
vd196s d196s 0 1.2 ac 0
vg196s g196s 0 -1.8 ac 0
vs196s s196s 0 0 ac 1
vb196s b196s 0 1.5 ac 0
x196b d196b g196b s196b b196b sky130_fd_pr__rf_pfet_01v8_bM02W3p00 ad=0.421 pd=3.29 as=0.843 ps=6.58 l=0.15 m=2 nrd=133.33 nrs=66.67
vd196b d196b 0 1.2 ac 0
vg196b g196b 0 -1.8 ac 0
vs196b s196b 0 0 ac 0
vb196b b196b 0 1.5 ac 1
* device x197 sky130_fd_pr__rf_pfet_01v8_bM02W5p00 -0.05 -1.2 0.001
x197d d197d g197d s197d b197d sky130_fd_pr__rf_pfet_01v8_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.15 m=2 nrd=80.00 nrs=40.00
vd197d d197d 0 -0.05 ac 1
vg197d g197d 0 -1.2 ac 0
vs197d s197d 0 0 ac 0
vb197d b197d 0 0.001 ac 0
x197g d197g g197g s197g b197g sky130_fd_pr__rf_pfet_01v8_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.15 m=2 nrd=80.00 nrs=40.00
vd197g d197g 0 -0.05 ac 0
vg197g g197g 0 -1.2 ac 1
vs197g s197g 0 0 ac 0
vb197g b197g 0 0.001 ac 0
x197s d197s g197s s197s b197s sky130_fd_pr__rf_pfet_01v8_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.15 m=2 nrd=80.00 nrs=40.00
vd197s d197s 0 -0.05 ac 0
vg197s g197s 0 -1.2 ac 0
vs197s s197s 0 0 ac 1
vb197s b197s 0 0.001 ac 0
x197b d197b g197b s197b b197b sky130_fd_pr__rf_pfet_01v8_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.15 m=2 nrd=80.00 nrs=40.00
vd197b d197b 0 -0.05 ac 0
vg197b g197b 0 -1.2 ac 0
vs197b s197b 0 0 ac 0
vb197b b197b 0 0.001 ac 1
* device x198 sky130_fd_pr__rf_pfet_01v8_bM02W5p00 -0.6 -0.9 0.5
x198d d198d g198d s198d b198d sky130_fd_pr__rf_pfet_01v8_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.15 m=2 nrd=80.00 nrs=40.00
vd198d d198d 0 -0.6 ac 1
vg198d g198d 0 -0.9 ac 0
vs198d s198d 0 0 ac 0
vb198d b198d 0 0.5 ac 0
x198g d198g g198g s198g b198g sky130_fd_pr__rf_pfet_01v8_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.15 m=2 nrd=80.00 nrs=40.00
vd198g d198g 0 -0.6 ac 0
vg198g g198g 0 -0.9 ac 1
vs198g s198g 0 0 ac 0
vb198g b198g 0 0.5 ac 0
x198s d198s g198s s198s b198s sky130_fd_pr__rf_pfet_01v8_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.15 m=2 nrd=80.00 nrs=40.00
vd198s d198s 0 -0.6 ac 0
vg198s g198s 0 -0.9 ac 0
vs198s s198s 0 0 ac 1
vb198s b198s 0 0.5 ac 0
x198b d198b g198b s198b b198b sky130_fd_pr__rf_pfet_01v8_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.15 m=2 nrd=80.00 nrs=40.00
vd198b d198b 0 -0.6 ac 0
vg198b g198b 0 -0.9 ac 0
vs198b s198b 0 0 ac 0
vb198b b198b 0 0.5 ac 1
* device x199 sky130_fd_pr__rf_pfet_01v8_bM02W5p00 -1.8 -1.2 0.001
x199d d199d g199d s199d b199d sky130_fd_pr__rf_pfet_01v8_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.15 m=2 nrd=80.00 nrs=40.00
vd199d d199d 0 -1.8 ac 1
vg199d g199d 0 -1.2 ac 0
vs199d s199d 0 0 ac 0
vb199d b199d 0 0.001 ac 0
x199g d199g g199g s199g b199g sky130_fd_pr__rf_pfet_01v8_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.15 m=2 nrd=80.00 nrs=40.00
vd199g d199g 0 -1.8 ac 0
vg199g g199g 0 -1.2 ac 1
vs199g s199g 0 0 ac 0
vb199g b199g 0 0.001 ac 0
x199s d199s g199s s199s b199s sky130_fd_pr__rf_pfet_01v8_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.15 m=2 nrd=80.00 nrs=40.00
vd199s d199s 0 -1.8 ac 0
vg199s g199s 0 -1.2 ac 0
vs199s s199s 0 0 ac 1
vb199s b199s 0 0.001 ac 0
x199b d199b g199b s199b b199b sky130_fd_pr__rf_pfet_01v8_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.15 m=2 nrd=80.00 nrs=40.00
vd199b d199b 0 -1.8 ac 0
vg199b g199b 0 -1.2 ac 0
vs199b s199b 0 0 ac 0
vb199b b199b 0 0.001 ac 1
* device x200 sky130_fd_pr__rf_pfet_01v8_bM02W5p00 -1.8 -1.8 0.9
x200d d200d g200d s200d b200d sky130_fd_pr__rf_pfet_01v8_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.15 m=2 nrd=80.00 nrs=40.00
vd200d d200d 0 -1.8 ac 1
vg200d g200d 0 -1.8 ac 0
vs200d s200d 0 0 ac 0
vb200d b200d 0 0.9 ac 0
x200g d200g g200g s200g b200g sky130_fd_pr__rf_pfet_01v8_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.15 m=2 nrd=80.00 nrs=40.00
vd200g d200g 0 -1.8 ac 0
vg200g g200g 0 -1.8 ac 1
vs200g s200g 0 0 ac 0
vb200g b200g 0 0.9 ac 0
x200s d200s g200s s200s b200s sky130_fd_pr__rf_pfet_01v8_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.15 m=2 nrd=80.00 nrs=40.00
vd200s d200s 0 -1.8 ac 0
vg200s g200s 0 -1.8 ac 0
vs200s s200s 0 0 ac 1
vb200s b200s 0 0.9 ac 0
x200b d200b g200b s200b b200b sky130_fd_pr__rf_pfet_01v8_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.15 m=2 nrd=80.00 nrs=40.00
vd200b d200b 0 -1.8 ac 0
vg200b g200b 0 -1.8 ac 0
vs200b s200b 0 0 ac 0
vb200b b200b 0 0.9 ac 1
* device x201 sky130_fd_pr__rf_pfet_01v8_bM02W5p00 -1.2 -0.5 0.001
x201d d201d g201d s201d b201d sky130_fd_pr__rf_pfet_01v8_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.15 m=2 nrd=80.00 nrs=40.00
vd201d d201d 0 -1.2 ac 1
vg201d g201d 0 -0.5 ac 0
vs201d s201d 0 0 ac 0
vb201d b201d 0 0.001 ac 0
x201g d201g g201g s201g b201g sky130_fd_pr__rf_pfet_01v8_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.15 m=2 nrd=80.00 nrs=40.00
vd201g d201g 0 -1.2 ac 0
vg201g g201g 0 -0.5 ac 1
vs201g s201g 0 0 ac 0
vb201g b201g 0 0.001 ac 0
x201s d201s g201s s201s b201s sky130_fd_pr__rf_pfet_01v8_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.15 m=2 nrd=80.00 nrs=40.00
vd201s d201s 0 -1.2 ac 0
vg201s g201s 0 -0.5 ac 0
vs201s s201s 0 0 ac 1
vb201s b201s 0 0.001 ac 0
x201b d201b g201b s201b b201b sky130_fd_pr__rf_pfet_01v8_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.15 m=2 nrd=80.00 nrs=40.00
vd201b d201b 0 -1.2 ac 0
vg201b g201b 0 -0.5 ac 0
vs201b s201b 0 0 ac 0
vb201b b201b 0 0.001 ac 1
* device x202 sky130_fd_pr__rf_pfet_01v8_bM02W5p00 0.6 -1.2 1
x202d d202d g202d s202d b202d sky130_fd_pr__rf_pfet_01v8_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.15 m=2 nrd=80.00 nrs=40.00
vd202d d202d 0 0.6 ac 1
vg202d g202d 0 -1.2 ac 0
vs202d s202d 0 0 ac 0
vb202d b202d 0 1 ac 0
x202g d202g g202g s202g b202g sky130_fd_pr__rf_pfet_01v8_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.15 m=2 nrd=80.00 nrs=40.00
vd202g d202g 0 0.6 ac 0
vg202g g202g 0 -1.2 ac 1
vs202g s202g 0 0 ac 0
vb202g b202g 0 1 ac 0
x202s d202s g202s s202s b202s sky130_fd_pr__rf_pfet_01v8_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.15 m=2 nrd=80.00 nrs=40.00
vd202s d202s 0 0.6 ac 0
vg202s g202s 0 -1.2 ac 0
vs202s s202s 0 0 ac 1
vb202s b202s 0 1 ac 0
x202b d202b g202b s202b b202b sky130_fd_pr__rf_pfet_01v8_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.15 m=2 nrd=80.00 nrs=40.00
vd202b d202b 0 0.6 ac 0
vg202b g202b 0 -1.2 ac 0
vs202b s202b 0 0 ac 0
vb202b b202b 0 1 ac 1
* device x203 sky130_fd_pr__rf_pfet_01v8_bM02W5p00 1.2 -1.8 1.5
x203d d203d g203d s203d b203d sky130_fd_pr__rf_pfet_01v8_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.15 m=2 nrd=80.00 nrs=40.00
vd203d d203d 0 1.2 ac 1
vg203d g203d 0 -1.8 ac 0
vs203d s203d 0 0 ac 0
vb203d b203d 0 1.5 ac 0
x203g d203g g203g s203g b203g sky130_fd_pr__rf_pfet_01v8_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.15 m=2 nrd=80.00 nrs=40.00
vd203g d203g 0 1.2 ac 0
vg203g g203g 0 -1.8 ac 1
vs203g s203g 0 0 ac 0
vb203g b203g 0 1.5 ac 0
x203s d203s g203s s203s b203s sky130_fd_pr__rf_pfet_01v8_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.15 m=2 nrd=80.00 nrs=40.00
vd203s d203s 0 1.2 ac 0
vg203s g203s 0 -1.8 ac 0
vs203s s203s 0 0 ac 1
vb203s b203s 0 1.5 ac 0
x203b d203b g203b s203b b203b sky130_fd_pr__rf_pfet_01v8_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.15 m=2 nrd=80.00 nrs=40.00
vd203b d203b 0 1.2 ac 0
vg203b g203b 0 -1.8 ac 0
vs203b s203b 0 0 ac 0
vb203b b203b 0 1.5 ac 1
* device x204 sky130_fd_pr__rf_pfet_01v8_bM04W3p00 -0.05 -1.2 0.001
x204d d204d g204d s204d b204d sky130_fd_pr__rf_pfet_01v8_bM04W3p00 ad=0.421 pd=3.29 as=0.632 ps=4.94 l=0.15 m=4 nrd=133.33 nrs=88.89
vd204d d204d 0 -0.05 ac 1
vg204d g204d 0 -1.2 ac 0
vs204d s204d 0 0 ac 0
vb204d b204d 0 0.001 ac 0
x204g d204g g204g s204g b204g sky130_fd_pr__rf_pfet_01v8_bM04W3p00 ad=0.421 pd=3.29 as=0.632 ps=4.94 l=0.15 m=4 nrd=133.33 nrs=88.89
vd204g d204g 0 -0.05 ac 0
vg204g g204g 0 -1.2 ac 1
vs204g s204g 0 0 ac 0
vb204g b204g 0 0.001 ac 0
x204s d204s g204s s204s b204s sky130_fd_pr__rf_pfet_01v8_bM04W3p00 ad=0.421 pd=3.29 as=0.632 ps=4.94 l=0.15 m=4 nrd=133.33 nrs=88.89
vd204s d204s 0 -0.05 ac 0
vg204s g204s 0 -1.2 ac 0
vs204s s204s 0 0 ac 1
vb204s b204s 0 0.001 ac 0
x204b d204b g204b s204b b204b sky130_fd_pr__rf_pfet_01v8_bM04W3p00 ad=0.421 pd=3.29 as=0.632 ps=4.94 l=0.15 m=4 nrd=133.33 nrs=88.89
vd204b d204b 0 -0.05 ac 0
vg204b g204b 0 -1.2 ac 0
vs204b s204b 0 0 ac 0
vb204b b204b 0 0.001 ac 1
* device x205 sky130_fd_pr__rf_pfet_01v8_bM04W3p00 -0.6 -0.9 0.5
x205d d205d g205d s205d b205d sky130_fd_pr__rf_pfet_01v8_bM04W3p00 ad=0.421 pd=3.29 as=0.632 ps=4.94 l=0.15 m=4 nrd=133.33 nrs=88.89
vd205d d205d 0 -0.6 ac 1
vg205d g205d 0 -0.9 ac 0
vs205d s205d 0 0 ac 0
vb205d b205d 0 0.5 ac 0
x205g d205g g205g s205g b205g sky130_fd_pr__rf_pfet_01v8_bM04W3p00 ad=0.421 pd=3.29 as=0.632 ps=4.94 l=0.15 m=4 nrd=133.33 nrs=88.89
vd205g d205g 0 -0.6 ac 0
vg205g g205g 0 -0.9 ac 1
vs205g s205g 0 0 ac 0
vb205g b205g 0 0.5 ac 0
x205s d205s g205s s205s b205s sky130_fd_pr__rf_pfet_01v8_bM04W3p00 ad=0.421 pd=3.29 as=0.632 ps=4.94 l=0.15 m=4 nrd=133.33 nrs=88.89
vd205s d205s 0 -0.6 ac 0
vg205s g205s 0 -0.9 ac 0
vs205s s205s 0 0 ac 1
vb205s b205s 0 0.5 ac 0
x205b d205b g205b s205b b205b sky130_fd_pr__rf_pfet_01v8_bM04W3p00 ad=0.421 pd=3.29 as=0.632 ps=4.94 l=0.15 m=4 nrd=133.33 nrs=88.89
vd205b d205b 0 -0.6 ac 0
vg205b g205b 0 -0.9 ac 0
vs205b s205b 0 0 ac 0
vb205b b205b 0 0.5 ac 1
* device x206 sky130_fd_pr__rf_pfet_01v8_bM04W3p00 -1.8 -1.2 0.001
x206d d206d g206d s206d b206d sky130_fd_pr__rf_pfet_01v8_bM04W3p00 ad=0.421 pd=3.29 as=0.632 ps=4.94 l=0.15 m=4 nrd=133.33 nrs=88.89
vd206d d206d 0 -1.8 ac 1
vg206d g206d 0 -1.2 ac 0
vs206d s206d 0 0 ac 0
vb206d b206d 0 0.001 ac 0
x206g d206g g206g s206g b206g sky130_fd_pr__rf_pfet_01v8_bM04W3p00 ad=0.421 pd=3.29 as=0.632 ps=4.94 l=0.15 m=4 nrd=133.33 nrs=88.89
vd206g d206g 0 -1.8 ac 0
vg206g g206g 0 -1.2 ac 1
vs206g s206g 0 0 ac 0
vb206g b206g 0 0.001 ac 0
x206s d206s g206s s206s b206s sky130_fd_pr__rf_pfet_01v8_bM04W3p00 ad=0.421 pd=3.29 as=0.632 ps=4.94 l=0.15 m=4 nrd=133.33 nrs=88.89
vd206s d206s 0 -1.8 ac 0
vg206s g206s 0 -1.2 ac 0
vs206s s206s 0 0 ac 1
vb206s b206s 0 0.001 ac 0
x206b d206b g206b s206b b206b sky130_fd_pr__rf_pfet_01v8_bM04W3p00 ad=0.421 pd=3.29 as=0.632 ps=4.94 l=0.15 m=4 nrd=133.33 nrs=88.89
vd206b d206b 0 -1.8 ac 0
vg206b g206b 0 -1.2 ac 0
vs206b s206b 0 0 ac 0
vb206b b206b 0 0.001 ac 1
* device x207 sky130_fd_pr__rf_pfet_01v8_bM04W3p00 -1.8 -1.8 0.9
x207d d207d g207d s207d b207d sky130_fd_pr__rf_pfet_01v8_bM04W3p00 ad=0.421 pd=3.29 as=0.632 ps=4.94 l=0.15 m=4 nrd=133.33 nrs=88.89
vd207d d207d 0 -1.8 ac 1
vg207d g207d 0 -1.8 ac 0
vs207d s207d 0 0 ac 0
vb207d b207d 0 0.9 ac 0
x207g d207g g207g s207g b207g sky130_fd_pr__rf_pfet_01v8_bM04W3p00 ad=0.421 pd=3.29 as=0.632 ps=4.94 l=0.15 m=4 nrd=133.33 nrs=88.89
vd207g d207g 0 -1.8 ac 0
vg207g g207g 0 -1.8 ac 1
vs207g s207g 0 0 ac 0
vb207g b207g 0 0.9 ac 0
x207s d207s g207s s207s b207s sky130_fd_pr__rf_pfet_01v8_bM04W3p00 ad=0.421 pd=3.29 as=0.632 ps=4.94 l=0.15 m=4 nrd=133.33 nrs=88.89
vd207s d207s 0 -1.8 ac 0
vg207s g207s 0 -1.8 ac 0
vs207s s207s 0 0 ac 1
vb207s b207s 0 0.9 ac 0
x207b d207b g207b s207b b207b sky130_fd_pr__rf_pfet_01v8_bM04W3p00 ad=0.421 pd=3.29 as=0.632 ps=4.94 l=0.15 m=4 nrd=133.33 nrs=88.89
vd207b d207b 0 -1.8 ac 0
vg207b g207b 0 -1.8 ac 0
vs207b s207b 0 0 ac 0
vb207b b207b 0 0.9 ac 1
* device x208 sky130_fd_pr__rf_pfet_01v8_bM04W3p00 -1.2 -0.5 0.001
x208d d208d g208d s208d b208d sky130_fd_pr__rf_pfet_01v8_bM04W3p00 ad=0.421 pd=3.29 as=0.632 ps=4.94 l=0.15 m=4 nrd=133.33 nrs=88.89
vd208d d208d 0 -1.2 ac 1
vg208d g208d 0 -0.5 ac 0
vs208d s208d 0 0 ac 0
vb208d b208d 0 0.001 ac 0
x208g d208g g208g s208g b208g sky130_fd_pr__rf_pfet_01v8_bM04W3p00 ad=0.421 pd=3.29 as=0.632 ps=4.94 l=0.15 m=4 nrd=133.33 nrs=88.89
vd208g d208g 0 -1.2 ac 0
vg208g g208g 0 -0.5 ac 1
vs208g s208g 0 0 ac 0
vb208g b208g 0 0.001 ac 0
x208s d208s g208s s208s b208s sky130_fd_pr__rf_pfet_01v8_bM04W3p00 ad=0.421 pd=3.29 as=0.632 ps=4.94 l=0.15 m=4 nrd=133.33 nrs=88.89
vd208s d208s 0 -1.2 ac 0
vg208s g208s 0 -0.5 ac 0
vs208s s208s 0 0 ac 1
vb208s b208s 0 0.001 ac 0
x208b d208b g208b s208b b208b sky130_fd_pr__rf_pfet_01v8_bM04W3p00 ad=0.421 pd=3.29 as=0.632 ps=4.94 l=0.15 m=4 nrd=133.33 nrs=88.89
vd208b d208b 0 -1.2 ac 0
vg208b g208b 0 -0.5 ac 0
vs208b s208b 0 0 ac 0
vb208b b208b 0 0.001 ac 1
* device x209 sky130_fd_pr__rf_pfet_01v8_bM04W3p00 0.6 -1.2 1
x209d d209d g209d s209d b209d sky130_fd_pr__rf_pfet_01v8_bM04W3p00 ad=0.421 pd=3.29 as=0.632 ps=4.94 l=0.15 m=4 nrd=133.33 nrs=88.89
vd209d d209d 0 0.6 ac 1
vg209d g209d 0 -1.2 ac 0
vs209d s209d 0 0 ac 0
vb209d b209d 0 1 ac 0
x209g d209g g209g s209g b209g sky130_fd_pr__rf_pfet_01v8_bM04W3p00 ad=0.421 pd=3.29 as=0.632 ps=4.94 l=0.15 m=4 nrd=133.33 nrs=88.89
vd209g d209g 0 0.6 ac 0
vg209g g209g 0 -1.2 ac 1
vs209g s209g 0 0 ac 0
vb209g b209g 0 1 ac 0
x209s d209s g209s s209s b209s sky130_fd_pr__rf_pfet_01v8_bM04W3p00 ad=0.421 pd=3.29 as=0.632 ps=4.94 l=0.15 m=4 nrd=133.33 nrs=88.89
vd209s d209s 0 0.6 ac 0
vg209s g209s 0 -1.2 ac 0
vs209s s209s 0 0 ac 1
vb209s b209s 0 1 ac 0
x209b d209b g209b s209b b209b sky130_fd_pr__rf_pfet_01v8_bM04W3p00 ad=0.421 pd=3.29 as=0.632 ps=4.94 l=0.15 m=4 nrd=133.33 nrs=88.89
vd209b d209b 0 0.6 ac 0
vg209b g209b 0 -1.2 ac 0
vs209b s209b 0 0 ac 0
vb209b b209b 0 1 ac 1
* device x210 sky130_fd_pr__rf_pfet_01v8_bM04W3p00 1.2 -1.8 1.5
x210d d210d g210d s210d b210d sky130_fd_pr__rf_pfet_01v8_bM04W3p00 ad=0.421 pd=3.29 as=0.632 ps=4.94 l=0.15 m=4 nrd=133.33 nrs=88.89
vd210d d210d 0 1.2 ac 1
vg210d g210d 0 -1.8 ac 0
vs210d s210d 0 0 ac 0
vb210d b210d 0 1.5 ac 0
x210g d210g g210g s210g b210g sky130_fd_pr__rf_pfet_01v8_bM04W3p00 ad=0.421 pd=3.29 as=0.632 ps=4.94 l=0.15 m=4 nrd=133.33 nrs=88.89
vd210g d210g 0 1.2 ac 0
vg210g g210g 0 -1.8 ac 1
vs210g s210g 0 0 ac 0
vb210g b210g 0 1.5 ac 0
x210s d210s g210s s210s b210s sky130_fd_pr__rf_pfet_01v8_bM04W3p00 ad=0.421 pd=3.29 as=0.632 ps=4.94 l=0.15 m=4 nrd=133.33 nrs=88.89
vd210s d210s 0 1.2 ac 0
vg210s g210s 0 -1.8 ac 0
vs210s s210s 0 0 ac 1
vb210s b210s 0 1.5 ac 0
x210b d210b g210b s210b b210b sky130_fd_pr__rf_pfet_01v8_bM04W3p00 ad=0.421 pd=3.29 as=0.632 ps=4.94 l=0.15 m=4 nrd=133.33 nrs=88.89
vd210b d210b 0 1.2 ac 0
vg210b g210b 0 -1.8 ac 0
vs210b s210b 0 0 ac 0
vb210b b210b 0 1.5 ac 1
* device x211 sky130_fd_pr__rf_pfet_01v8_bM04W5p00 -0.05 -1.2 0.001
x211d d211d g211d s211d b211d sky130_fd_pr__rf_pfet_01v8_bM04W5p00 ad=0.707 pd=5.33 as=1.061 ps=8.00 l=0.15 m=4 nrd=80.00 nrs=53.33
vd211d d211d 0 -0.05 ac 1
vg211d g211d 0 -1.2 ac 0
vs211d s211d 0 0 ac 0
vb211d b211d 0 0.001 ac 0
x211g d211g g211g s211g b211g sky130_fd_pr__rf_pfet_01v8_bM04W5p00 ad=0.707 pd=5.33 as=1.061 ps=8.00 l=0.15 m=4 nrd=80.00 nrs=53.33
vd211g d211g 0 -0.05 ac 0
vg211g g211g 0 -1.2 ac 1
vs211g s211g 0 0 ac 0
vb211g b211g 0 0.001 ac 0
x211s d211s g211s s211s b211s sky130_fd_pr__rf_pfet_01v8_bM04W5p00 ad=0.707 pd=5.33 as=1.061 ps=8.00 l=0.15 m=4 nrd=80.00 nrs=53.33
vd211s d211s 0 -0.05 ac 0
vg211s g211s 0 -1.2 ac 0
vs211s s211s 0 0 ac 1
vb211s b211s 0 0.001 ac 0
x211b d211b g211b s211b b211b sky130_fd_pr__rf_pfet_01v8_bM04W5p00 ad=0.707 pd=5.33 as=1.061 ps=8.00 l=0.15 m=4 nrd=80.00 nrs=53.33
vd211b d211b 0 -0.05 ac 0
vg211b g211b 0 -1.2 ac 0
vs211b s211b 0 0 ac 0
vb211b b211b 0 0.001 ac 1
* device x212 sky130_fd_pr__rf_pfet_01v8_bM04W5p00 -0.6 -0.9 0.5
x212d d212d g212d s212d b212d sky130_fd_pr__rf_pfet_01v8_bM04W5p00 ad=0.707 pd=5.33 as=1.061 ps=8.00 l=0.15 m=4 nrd=80.00 nrs=53.33
vd212d d212d 0 -0.6 ac 1
vg212d g212d 0 -0.9 ac 0
vs212d s212d 0 0 ac 0
vb212d b212d 0 0.5 ac 0
x212g d212g g212g s212g b212g sky130_fd_pr__rf_pfet_01v8_bM04W5p00 ad=0.707 pd=5.33 as=1.061 ps=8.00 l=0.15 m=4 nrd=80.00 nrs=53.33
vd212g d212g 0 -0.6 ac 0
vg212g g212g 0 -0.9 ac 1
vs212g s212g 0 0 ac 0
vb212g b212g 0 0.5 ac 0
x212s d212s g212s s212s b212s sky130_fd_pr__rf_pfet_01v8_bM04W5p00 ad=0.707 pd=5.33 as=1.061 ps=8.00 l=0.15 m=4 nrd=80.00 nrs=53.33
vd212s d212s 0 -0.6 ac 0
vg212s g212s 0 -0.9 ac 0
vs212s s212s 0 0 ac 1
vb212s b212s 0 0.5 ac 0
x212b d212b g212b s212b b212b sky130_fd_pr__rf_pfet_01v8_bM04W5p00 ad=0.707 pd=5.33 as=1.061 ps=8.00 l=0.15 m=4 nrd=80.00 nrs=53.33
vd212b d212b 0 -0.6 ac 0
vg212b g212b 0 -0.9 ac 0
vs212b s212b 0 0 ac 0
vb212b b212b 0 0.5 ac 1
* device x213 sky130_fd_pr__rf_pfet_01v8_bM04W5p00 -1.8 -1.2 0.001
x213d d213d g213d s213d b213d sky130_fd_pr__rf_pfet_01v8_bM04W5p00 ad=0.707 pd=5.33 as=1.061 ps=8.00 l=0.15 m=4 nrd=80.00 nrs=53.33
vd213d d213d 0 -1.8 ac 1
vg213d g213d 0 -1.2 ac 0
vs213d s213d 0 0 ac 0
vb213d b213d 0 0.001 ac 0
x213g d213g g213g s213g b213g sky130_fd_pr__rf_pfet_01v8_bM04W5p00 ad=0.707 pd=5.33 as=1.061 ps=8.00 l=0.15 m=4 nrd=80.00 nrs=53.33
vd213g d213g 0 -1.8 ac 0
vg213g g213g 0 -1.2 ac 1
vs213g s213g 0 0 ac 0
vb213g b213g 0 0.001 ac 0
x213s d213s g213s s213s b213s sky130_fd_pr__rf_pfet_01v8_bM04W5p00 ad=0.707 pd=5.33 as=1.061 ps=8.00 l=0.15 m=4 nrd=80.00 nrs=53.33
vd213s d213s 0 -1.8 ac 0
vg213s g213s 0 -1.2 ac 0
vs213s s213s 0 0 ac 1
vb213s b213s 0 0.001 ac 0
x213b d213b g213b s213b b213b sky130_fd_pr__rf_pfet_01v8_bM04W5p00 ad=0.707 pd=5.33 as=1.061 ps=8.00 l=0.15 m=4 nrd=80.00 nrs=53.33
vd213b d213b 0 -1.8 ac 0
vg213b g213b 0 -1.2 ac 0
vs213b s213b 0 0 ac 0
vb213b b213b 0 0.001 ac 1
* device x214 sky130_fd_pr__rf_pfet_01v8_bM04W5p00 -1.8 -1.8 0.9
x214d d214d g214d s214d b214d sky130_fd_pr__rf_pfet_01v8_bM04W5p00 ad=0.707 pd=5.33 as=1.061 ps=8.00 l=0.15 m=4 nrd=80.00 nrs=53.33
vd214d d214d 0 -1.8 ac 1
vg214d g214d 0 -1.8 ac 0
vs214d s214d 0 0 ac 0
vb214d b214d 0 0.9 ac 0
x214g d214g g214g s214g b214g sky130_fd_pr__rf_pfet_01v8_bM04W5p00 ad=0.707 pd=5.33 as=1.061 ps=8.00 l=0.15 m=4 nrd=80.00 nrs=53.33
vd214g d214g 0 -1.8 ac 0
vg214g g214g 0 -1.8 ac 1
vs214g s214g 0 0 ac 0
vb214g b214g 0 0.9 ac 0
x214s d214s g214s s214s b214s sky130_fd_pr__rf_pfet_01v8_bM04W5p00 ad=0.707 pd=5.33 as=1.061 ps=8.00 l=0.15 m=4 nrd=80.00 nrs=53.33
vd214s d214s 0 -1.8 ac 0
vg214s g214s 0 -1.8 ac 0
vs214s s214s 0 0 ac 1
vb214s b214s 0 0.9 ac 0
x214b d214b g214b s214b b214b sky130_fd_pr__rf_pfet_01v8_bM04W5p00 ad=0.707 pd=5.33 as=1.061 ps=8.00 l=0.15 m=4 nrd=80.00 nrs=53.33
vd214b d214b 0 -1.8 ac 0
vg214b g214b 0 -1.8 ac 0
vs214b s214b 0 0 ac 0
vb214b b214b 0 0.9 ac 1
* device x215 sky130_fd_pr__rf_pfet_01v8_bM04W5p00 -1.2 -0.5 0.001
x215d d215d g215d s215d b215d sky130_fd_pr__rf_pfet_01v8_bM04W5p00 ad=0.707 pd=5.33 as=1.061 ps=8.00 l=0.15 m=4 nrd=80.00 nrs=53.33
vd215d d215d 0 -1.2 ac 1
vg215d g215d 0 -0.5 ac 0
vs215d s215d 0 0 ac 0
vb215d b215d 0 0.001 ac 0
x215g d215g g215g s215g b215g sky130_fd_pr__rf_pfet_01v8_bM04W5p00 ad=0.707 pd=5.33 as=1.061 ps=8.00 l=0.15 m=4 nrd=80.00 nrs=53.33
vd215g d215g 0 -1.2 ac 0
vg215g g215g 0 -0.5 ac 1
vs215g s215g 0 0 ac 0
vb215g b215g 0 0.001 ac 0
x215s d215s g215s s215s b215s sky130_fd_pr__rf_pfet_01v8_bM04W5p00 ad=0.707 pd=5.33 as=1.061 ps=8.00 l=0.15 m=4 nrd=80.00 nrs=53.33
vd215s d215s 0 -1.2 ac 0
vg215s g215s 0 -0.5 ac 0
vs215s s215s 0 0 ac 1
vb215s b215s 0 0.001 ac 0
x215b d215b g215b s215b b215b sky130_fd_pr__rf_pfet_01v8_bM04W5p00 ad=0.707 pd=5.33 as=1.061 ps=8.00 l=0.15 m=4 nrd=80.00 nrs=53.33
vd215b d215b 0 -1.2 ac 0
vg215b g215b 0 -0.5 ac 0
vs215b s215b 0 0 ac 0
vb215b b215b 0 0.001 ac 1
* device x216 sky130_fd_pr__rf_pfet_01v8_bM04W5p00 0.6 -1.2 1
x216d d216d g216d s216d b216d sky130_fd_pr__rf_pfet_01v8_bM04W5p00 ad=0.707 pd=5.33 as=1.061 ps=8.00 l=0.15 m=4 nrd=80.00 nrs=53.33
vd216d d216d 0 0.6 ac 1
vg216d g216d 0 -1.2 ac 0
vs216d s216d 0 0 ac 0
vb216d b216d 0 1 ac 0
x216g d216g g216g s216g b216g sky130_fd_pr__rf_pfet_01v8_bM04W5p00 ad=0.707 pd=5.33 as=1.061 ps=8.00 l=0.15 m=4 nrd=80.00 nrs=53.33
vd216g d216g 0 0.6 ac 0
vg216g g216g 0 -1.2 ac 1
vs216g s216g 0 0 ac 0
vb216g b216g 0 1 ac 0
x216s d216s g216s s216s b216s sky130_fd_pr__rf_pfet_01v8_bM04W5p00 ad=0.707 pd=5.33 as=1.061 ps=8.00 l=0.15 m=4 nrd=80.00 nrs=53.33
vd216s d216s 0 0.6 ac 0
vg216s g216s 0 -1.2 ac 0
vs216s s216s 0 0 ac 1
vb216s b216s 0 1 ac 0
x216b d216b g216b s216b b216b sky130_fd_pr__rf_pfet_01v8_bM04W5p00 ad=0.707 pd=5.33 as=1.061 ps=8.00 l=0.15 m=4 nrd=80.00 nrs=53.33
vd216b d216b 0 0.6 ac 0
vg216b g216b 0 -1.2 ac 0
vs216b s216b 0 0 ac 0
vb216b b216b 0 1 ac 1
* device x217 sky130_fd_pr__rf_pfet_01v8_bM04W5p00 1.2 -1.8 1.5
x217d d217d g217d s217d b217d sky130_fd_pr__rf_pfet_01v8_bM04W5p00 ad=0.707 pd=5.33 as=1.061 ps=8.00 l=0.15 m=4 nrd=80.00 nrs=53.33
vd217d d217d 0 1.2 ac 1
vg217d g217d 0 -1.8 ac 0
vs217d s217d 0 0 ac 0
vb217d b217d 0 1.5 ac 0
x217g d217g g217g s217g b217g sky130_fd_pr__rf_pfet_01v8_bM04W5p00 ad=0.707 pd=5.33 as=1.061 ps=8.00 l=0.15 m=4 nrd=80.00 nrs=53.33
vd217g d217g 0 1.2 ac 0
vg217g g217g 0 -1.8 ac 1
vs217g s217g 0 0 ac 0
vb217g b217g 0 1.5 ac 0
x217s d217s g217s s217s b217s sky130_fd_pr__rf_pfet_01v8_bM04W5p00 ad=0.707 pd=5.33 as=1.061 ps=8.00 l=0.15 m=4 nrd=80.00 nrs=53.33
vd217s d217s 0 1.2 ac 0
vg217s g217s 0 -1.8 ac 0
vs217s s217s 0 0 ac 1
vb217s b217s 0 1.5 ac 0
x217b d217b g217b s217b b217b sky130_fd_pr__rf_pfet_01v8_bM04W5p00 ad=0.707 pd=5.33 as=1.061 ps=8.00 l=0.15 m=4 nrd=80.00 nrs=53.33
vd217b d217b 0 1.2 ac 0
vg217b g217b 0 -1.8 ac 0
vs217b s217b 0 0 ac 0
vb217b b217b 0 1.5 ac 1
.end
