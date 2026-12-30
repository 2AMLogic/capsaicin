* Capacitance of conducting pinned gf180mcu wrappers by AC analysis at 1 MHz.
* reltol: 1e-3
* C[i][j] = -imag(i(v<i>_<device><j>)) / (2 pi f), the source of terminal j excited.
.include "$CAPSAICIN_PDK_GF180MCU/design.spice"
.lib "$CAPSAICIN_PDK_GF180MCU/sm141064.spice" typical
.temp 27
* device x1 nfet_03v3_dss 0.05 1.2 -0.001
x1d d1d g1d s1d b1d nfet_03v3_dss w=10u l=0.28u
vd1d d1d 0 0.05 ac 1
vg1d g1d 0 1.2 ac 0
vs1d s1d 0 0 ac 0
vb1d b1d 0 -0.001 ac 0
x1g d1g g1g s1g b1g nfet_03v3_dss w=10u l=0.28u
vd1g d1g 0 0.05 ac 0
vg1g g1g 0 1.2 ac 1
vs1g s1g 0 0 ac 0
vb1g b1g 0 -0.001 ac 0
x1s d1s g1s s1s b1s nfet_03v3_dss w=10u l=0.28u
vd1s d1s 0 0.05 ac 0
vg1s g1s 0 1.2 ac 0
vs1s s1s 0 0 ac 1
vb1s b1s 0 -0.001 ac 0
x1b d1b g1b s1b b1b nfet_03v3_dss w=10u l=0.28u
vd1b d1b 0 0.05 ac 0
vg1b g1b 0 1.2 ac 0
vs1b s1b 0 0 ac 0
vb1b b1b 0 -0.001 ac 1
* device x2 nfet_03v3_dss 0.6 0.9 -0.5
x2d d2d g2d s2d b2d nfet_03v3_dss w=10u l=0.28u
vd2d d2d 0 0.6 ac 1
vg2d g2d 0 0.9 ac 0
vs2d s2d 0 0 ac 0
vb2d b2d 0 -0.5 ac 0
x2g d2g g2g s2g b2g nfet_03v3_dss w=10u l=0.28u
vd2g d2g 0 0.6 ac 0
vg2g g2g 0 0.9 ac 1
vs2g s2g 0 0 ac 0
vb2g b2g 0 -0.5 ac 0
x2s d2s g2s s2s b2s nfet_03v3_dss w=10u l=0.28u
vd2s d2s 0 0.6 ac 0
vg2s g2s 0 0.9 ac 0
vs2s s2s 0 0 ac 1
vb2s b2s 0 -0.5 ac 0
x2b d2b g2b s2b b2b nfet_03v3_dss w=10u l=0.28u
vd2b d2b 0 0.6 ac 0
vg2b g2b 0 0.9 ac 0
vs2b s2b 0 0 ac 0
vb2b b2b 0 -0.5 ac 1
* device x3 nfet_03v3_dss 1.8 1.2 -0.001
x3d d3d g3d s3d b3d nfet_03v3_dss w=10u l=0.28u
vd3d d3d 0 1.8 ac 1
vg3d g3d 0 1.2 ac 0
vs3d s3d 0 0 ac 0
vb3d b3d 0 -0.001 ac 0
x3g d3g g3g s3g b3g nfet_03v3_dss w=10u l=0.28u
vd3g d3g 0 1.8 ac 0
vg3g g3g 0 1.2 ac 1
vs3g s3g 0 0 ac 0
vb3g b3g 0 -0.001 ac 0
x3s d3s g3s s3s b3s nfet_03v3_dss w=10u l=0.28u
vd3s d3s 0 1.8 ac 0
vg3s g3s 0 1.2 ac 0
vs3s s3s 0 0 ac 1
vb3s b3s 0 -0.001 ac 0
x3b d3b g3b s3b b3b nfet_03v3_dss w=10u l=0.28u
vd3b d3b 0 1.8 ac 0
vg3b g3b 0 1.2 ac 0
vs3b s3b 0 0 ac 0
vb3b b3b 0 -0.001 ac 1
* device x4 nfet_03v3_dss 1.8 1.8 -0.9
x4d d4d g4d s4d b4d nfet_03v3_dss w=10u l=0.28u
vd4d d4d 0 1.8 ac 1
vg4d g4d 0 1.8 ac 0
vs4d s4d 0 0 ac 0
vb4d b4d 0 -0.9 ac 0
x4g d4g g4g s4g b4g nfet_03v3_dss w=10u l=0.28u
vd4g d4g 0 1.8 ac 0
vg4g g4g 0 1.8 ac 1
vs4g s4g 0 0 ac 0
vb4g b4g 0 -0.9 ac 0
x4s d4s g4s s4s b4s nfet_03v3_dss w=10u l=0.28u
vd4s d4s 0 1.8 ac 0
vg4s g4s 0 1.8 ac 0
vs4s s4s 0 0 ac 1
vb4s b4s 0 -0.9 ac 0
x4b d4b g4b s4b b4b nfet_03v3_dss w=10u l=0.28u
vd4b d4b 0 1.8 ac 0
vg4b g4b 0 1.8 ac 0
vs4b s4b 0 0 ac 0
vb4b b4b 0 -0.9 ac 1
* device x5 nfet_03v3_dss 1.2 0.5 -0.001
x5d d5d g5d s5d b5d nfet_03v3_dss w=10u l=0.28u
vd5d d5d 0 1.2 ac 1
vg5d g5d 0 0.5 ac 0
vs5d s5d 0 0 ac 0
vb5d b5d 0 -0.001 ac 0
x5g d5g g5g s5g b5g nfet_03v3_dss w=10u l=0.28u
vd5g d5g 0 1.2 ac 0
vg5g g5g 0 0.5 ac 1
vs5g s5g 0 0 ac 0
vb5g b5g 0 -0.001 ac 0
x5s d5s g5s s5s b5s nfet_03v3_dss w=10u l=0.28u
vd5s d5s 0 1.2 ac 0
vg5s g5s 0 0.5 ac 0
vs5s s5s 0 0 ac 1
vb5s b5s 0 -0.001 ac 0
x5b d5b g5b s5b b5b nfet_03v3_dss w=10u l=0.28u
vd5b d5b 0 1.2 ac 0
vg5b g5b 0 0.5 ac 0
vs5b s5b 0 0 ac 0
vb5b b5b 0 -0.001 ac 1
* device x6 nfet_03v3_dss -0.6 1.2 -1
x6d d6d g6d s6d b6d nfet_03v3_dss w=10u l=0.28u
vd6d d6d 0 -0.6 ac 1
vg6d g6d 0 1.2 ac 0
vs6d s6d 0 0 ac 0
vb6d b6d 0 -1 ac 0
x6g d6g g6g s6g b6g nfet_03v3_dss w=10u l=0.28u
vd6g d6g 0 -0.6 ac 0
vg6g g6g 0 1.2 ac 1
vs6g s6g 0 0 ac 0
vb6g b6g 0 -1 ac 0
x6s d6s g6s s6s b6s nfet_03v3_dss w=10u l=0.28u
vd6s d6s 0 -0.6 ac 0
vg6s g6s 0 1.2 ac 0
vs6s s6s 0 0 ac 1
vb6s b6s 0 -1 ac 0
x6b d6b g6b s6b b6b nfet_03v3_dss w=10u l=0.28u
vd6b d6b 0 -0.6 ac 0
vg6b g6b 0 1.2 ac 0
vs6b s6b 0 0 ac 0
vb6b b6b 0 -1 ac 1
* device x7 nfet_03v3_dss -1.2 1.8 -1.5
x7d d7d g7d s7d b7d nfet_03v3_dss w=10u l=0.28u
vd7d d7d 0 -1.2 ac 1
vg7d g7d 0 1.8 ac 0
vs7d s7d 0 0 ac 0
vb7d b7d 0 -1.5 ac 0
x7g d7g g7g s7g b7g nfet_03v3_dss w=10u l=0.28u
vd7g d7g 0 -1.2 ac 0
vg7g g7g 0 1.8 ac 1
vs7g s7g 0 0 ac 0
vb7g b7g 0 -1.5 ac 0
x7s d7s g7s s7s b7s nfet_03v3_dss w=10u l=0.28u
vd7s d7s 0 -1.2 ac 0
vg7s g7s 0 1.8 ac 0
vs7s s7s 0 0 ac 1
vb7s b7s 0 -1.5 ac 0
x7b d7b g7b s7b b7b nfet_03v3_dss w=10u l=0.28u
vd7b d7b 0 -1.2 ac 0
vg7b g7b 0 1.8 ac 0
vs7b s7b 0 0 ac 0
vb7b b7b 0 -1.5 ac 1
* device x8 pfet_03v3_dss -0.05 -1.2 0.001
x8d d8d g8d s8d b8d pfet_03v3_dss w=10u l=0.28u
vd8d d8d 0 -0.05 ac 1
vg8d g8d 0 -1.2 ac 0
vs8d s8d 0 0 ac 0
vb8d b8d 0 0.001 ac 0
x8g d8g g8g s8g b8g pfet_03v3_dss w=10u l=0.28u
vd8g d8g 0 -0.05 ac 0
vg8g g8g 0 -1.2 ac 1
vs8g s8g 0 0 ac 0
vb8g b8g 0 0.001 ac 0
x8s d8s g8s s8s b8s pfet_03v3_dss w=10u l=0.28u
vd8s d8s 0 -0.05 ac 0
vg8s g8s 0 -1.2 ac 0
vs8s s8s 0 0 ac 1
vb8s b8s 0 0.001 ac 0
x8b d8b g8b s8b b8b pfet_03v3_dss w=10u l=0.28u
vd8b d8b 0 -0.05 ac 0
vg8b g8b 0 -1.2 ac 0
vs8b s8b 0 0 ac 0
vb8b b8b 0 0.001 ac 1
* device x9 pfet_03v3_dss -0.6 -0.9 0.5
x9d d9d g9d s9d b9d pfet_03v3_dss w=10u l=0.28u
vd9d d9d 0 -0.6 ac 1
vg9d g9d 0 -0.9 ac 0
vs9d s9d 0 0 ac 0
vb9d b9d 0 0.5 ac 0
x9g d9g g9g s9g b9g pfet_03v3_dss w=10u l=0.28u
vd9g d9g 0 -0.6 ac 0
vg9g g9g 0 -0.9 ac 1
vs9g s9g 0 0 ac 0
vb9g b9g 0 0.5 ac 0
x9s d9s g9s s9s b9s pfet_03v3_dss w=10u l=0.28u
vd9s d9s 0 -0.6 ac 0
vg9s g9s 0 -0.9 ac 0
vs9s s9s 0 0 ac 1
vb9s b9s 0 0.5 ac 0
x9b d9b g9b s9b b9b pfet_03v3_dss w=10u l=0.28u
vd9b d9b 0 -0.6 ac 0
vg9b g9b 0 -0.9 ac 0
vs9b s9b 0 0 ac 0
vb9b b9b 0 0.5 ac 1
* device x10 pfet_03v3_dss -1.8 -1.2 0.001
x10d d10d g10d s10d b10d pfet_03v3_dss w=10u l=0.28u
vd10d d10d 0 -1.8 ac 1
vg10d g10d 0 -1.2 ac 0
vs10d s10d 0 0 ac 0
vb10d b10d 0 0.001 ac 0
x10g d10g g10g s10g b10g pfet_03v3_dss w=10u l=0.28u
vd10g d10g 0 -1.8 ac 0
vg10g g10g 0 -1.2 ac 1
vs10g s10g 0 0 ac 0
vb10g b10g 0 0.001 ac 0
x10s d10s g10s s10s b10s pfet_03v3_dss w=10u l=0.28u
vd10s d10s 0 -1.8 ac 0
vg10s g10s 0 -1.2 ac 0
vs10s s10s 0 0 ac 1
vb10s b10s 0 0.001 ac 0
x10b d10b g10b s10b b10b pfet_03v3_dss w=10u l=0.28u
vd10b d10b 0 -1.8 ac 0
vg10b g10b 0 -1.2 ac 0
vs10b s10b 0 0 ac 0
vb10b b10b 0 0.001 ac 1
* device x11 pfet_03v3_dss -1.8 -1.8 0.9
x11d d11d g11d s11d b11d pfet_03v3_dss w=10u l=0.28u
vd11d d11d 0 -1.8 ac 1
vg11d g11d 0 -1.8 ac 0
vs11d s11d 0 0 ac 0
vb11d b11d 0 0.9 ac 0
x11g d11g g11g s11g b11g pfet_03v3_dss w=10u l=0.28u
vd11g d11g 0 -1.8 ac 0
vg11g g11g 0 -1.8 ac 1
vs11g s11g 0 0 ac 0
vb11g b11g 0 0.9 ac 0
x11s d11s g11s s11s b11s pfet_03v3_dss w=10u l=0.28u
vd11s d11s 0 -1.8 ac 0
vg11s g11s 0 -1.8 ac 0
vs11s s11s 0 0 ac 1
vb11s b11s 0 0.9 ac 0
x11b d11b g11b s11b b11b pfet_03v3_dss w=10u l=0.28u
vd11b d11b 0 -1.8 ac 0
vg11b g11b 0 -1.8 ac 0
vs11b s11b 0 0 ac 0
vb11b b11b 0 0.9 ac 1
* device x12 pfet_03v3_dss -1.2 -0.5 0.001
x12d d12d g12d s12d b12d pfet_03v3_dss w=10u l=0.28u
vd12d d12d 0 -1.2 ac 1
vg12d g12d 0 -0.5 ac 0
vs12d s12d 0 0 ac 0
vb12d b12d 0 0.001 ac 0
x12g d12g g12g s12g b12g pfet_03v3_dss w=10u l=0.28u
vd12g d12g 0 -1.2 ac 0
vg12g g12g 0 -0.5 ac 1
vs12g s12g 0 0 ac 0
vb12g b12g 0 0.001 ac 0
x12s d12s g12s s12s b12s pfet_03v3_dss w=10u l=0.28u
vd12s d12s 0 -1.2 ac 0
vg12s g12s 0 -0.5 ac 0
vs12s s12s 0 0 ac 1
vb12s b12s 0 0.001 ac 0
x12b d12b g12b s12b b12b pfet_03v3_dss w=10u l=0.28u
vd12b d12b 0 -1.2 ac 0
vg12b g12b 0 -0.5 ac 0
vs12b s12b 0 0 ac 0
vb12b b12b 0 0.001 ac 1
* device x13 pfet_03v3_dss 0.6 -1.2 1
x13d d13d g13d s13d b13d pfet_03v3_dss w=10u l=0.28u
vd13d d13d 0 0.6 ac 1
vg13d g13d 0 -1.2 ac 0
vs13d s13d 0 0 ac 0
vb13d b13d 0 1 ac 0
x13g d13g g13g s13g b13g pfet_03v3_dss w=10u l=0.28u
vd13g d13g 0 0.6 ac 0
vg13g g13g 0 -1.2 ac 1
vs13g s13g 0 0 ac 0
vb13g b13g 0 1 ac 0
x13s d13s g13s s13s b13s pfet_03v3_dss w=10u l=0.28u
vd13s d13s 0 0.6 ac 0
vg13s g13s 0 -1.2 ac 0
vs13s s13s 0 0 ac 1
vb13s b13s 0 1 ac 0
x13b d13b g13b s13b b13b pfet_03v3_dss w=10u l=0.28u
vd13b d13b 0 0.6 ac 0
vg13b g13b 0 -1.2 ac 0
vs13b s13b 0 0 ac 0
vb13b b13b 0 1 ac 1
* device x14 pfet_03v3_dss 1.2 -1.8 1.5
x14d d14d g14d s14d b14d pfet_03v3_dss w=10u l=0.28u
vd14d d14d 0 1.2 ac 1
vg14d g14d 0 -1.8 ac 0
vs14d s14d 0 0 ac 0
vb14d b14d 0 1.5 ac 0
x14g d14g g14g s14g b14g pfet_03v3_dss w=10u l=0.28u
vd14g d14g 0 1.2 ac 0
vg14g g14g 0 -1.8 ac 1
vs14g s14g 0 0 ac 0
vb14g b14g 0 1.5 ac 0
x14s d14s g14s s14s b14s pfet_03v3_dss w=10u l=0.28u
vd14s d14s 0 1.2 ac 0
vg14s g14s 0 -1.8 ac 0
vs14s s14s 0 0 ac 1
vb14s b14s 0 1.5 ac 0
x14b d14b g14b s14b b14b pfet_03v3_dss w=10u l=0.28u
vd14b d14b 0 1.2 ac 0
vg14b g14b 0 -1.8 ac 0
vs14b s14b 0 0 ac 0
vb14b b14b 0 1.5 ac 1
* device x15 nfet_06v0_dss 0.05 1.2 -0.001
x15d d15d g15d s15d b15d nfet_06v0_dss w=10u l=0.6u
vd15d d15d 0 0.05 ac 1
vg15d g15d 0 1.2 ac 0
vs15d s15d 0 0 ac 0
vb15d b15d 0 -0.001 ac 0
x15g d15g g15g s15g b15g nfet_06v0_dss w=10u l=0.6u
vd15g d15g 0 0.05 ac 0
vg15g g15g 0 1.2 ac 1
vs15g s15g 0 0 ac 0
vb15g b15g 0 -0.001 ac 0
x15s d15s g15s s15s b15s nfet_06v0_dss w=10u l=0.6u
vd15s d15s 0 0.05 ac 0
vg15s g15s 0 1.2 ac 0
vs15s s15s 0 0 ac 1
vb15s b15s 0 -0.001 ac 0
x15b d15b g15b s15b b15b nfet_06v0_dss w=10u l=0.6u
vd15b d15b 0 0.05 ac 0
vg15b g15b 0 1.2 ac 0
vs15b s15b 0 0 ac 0
vb15b b15b 0 -0.001 ac 1
* device x16 nfet_06v0_dss 0.6 0.9 -0.5
x16d d16d g16d s16d b16d nfet_06v0_dss w=10u l=0.6u
vd16d d16d 0 0.6 ac 1
vg16d g16d 0 0.9 ac 0
vs16d s16d 0 0 ac 0
vb16d b16d 0 -0.5 ac 0
x16g d16g g16g s16g b16g nfet_06v0_dss w=10u l=0.6u
vd16g d16g 0 0.6 ac 0
vg16g g16g 0 0.9 ac 1
vs16g s16g 0 0 ac 0
vb16g b16g 0 -0.5 ac 0
x16s d16s g16s s16s b16s nfet_06v0_dss w=10u l=0.6u
vd16s d16s 0 0.6 ac 0
vg16s g16s 0 0.9 ac 0
vs16s s16s 0 0 ac 1
vb16s b16s 0 -0.5 ac 0
x16b d16b g16b s16b b16b nfet_06v0_dss w=10u l=0.6u
vd16b d16b 0 0.6 ac 0
vg16b g16b 0 0.9 ac 0
vs16b s16b 0 0 ac 0
vb16b b16b 0 -0.5 ac 1
* device x17 nfet_06v0_dss 1.8 1.2 -0.001
x17d d17d g17d s17d b17d nfet_06v0_dss w=10u l=0.6u
vd17d d17d 0 1.8 ac 1
vg17d g17d 0 1.2 ac 0
vs17d s17d 0 0 ac 0
vb17d b17d 0 -0.001 ac 0
x17g d17g g17g s17g b17g nfet_06v0_dss w=10u l=0.6u
vd17g d17g 0 1.8 ac 0
vg17g g17g 0 1.2 ac 1
vs17g s17g 0 0 ac 0
vb17g b17g 0 -0.001 ac 0
x17s d17s g17s s17s b17s nfet_06v0_dss w=10u l=0.6u
vd17s d17s 0 1.8 ac 0
vg17s g17s 0 1.2 ac 0
vs17s s17s 0 0 ac 1
vb17s b17s 0 -0.001 ac 0
x17b d17b g17b s17b b17b nfet_06v0_dss w=10u l=0.6u
vd17b d17b 0 1.8 ac 0
vg17b g17b 0 1.2 ac 0
vs17b s17b 0 0 ac 0
vb17b b17b 0 -0.001 ac 1
* device x18 nfet_06v0_dss 1.8 1.8 -0.9
x18d d18d g18d s18d b18d nfet_06v0_dss w=10u l=0.6u
vd18d d18d 0 1.8 ac 1
vg18d g18d 0 1.8 ac 0
vs18d s18d 0 0 ac 0
vb18d b18d 0 -0.9 ac 0
x18g d18g g18g s18g b18g nfet_06v0_dss w=10u l=0.6u
vd18g d18g 0 1.8 ac 0
vg18g g18g 0 1.8 ac 1
vs18g s18g 0 0 ac 0
vb18g b18g 0 -0.9 ac 0
x18s d18s g18s s18s b18s nfet_06v0_dss w=10u l=0.6u
vd18s d18s 0 1.8 ac 0
vg18s g18s 0 1.8 ac 0
vs18s s18s 0 0 ac 1
vb18s b18s 0 -0.9 ac 0
x18b d18b g18b s18b b18b nfet_06v0_dss w=10u l=0.6u
vd18b d18b 0 1.8 ac 0
vg18b g18b 0 1.8 ac 0
vs18b s18b 0 0 ac 0
vb18b b18b 0 -0.9 ac 1
* device x19 nfet_06v0_dss 1.2 0.5 -0.001
x19d d19d g19d s19d b19d nfet_06v0_dss w=10u l=0.6u
vd19d d19d 0 1.2 ac 1
vg19d g19d 0 0.5 ac 0
vs19d s19d 0 0 ac 0
vb19d b19d 0 -0.001 ac 0
x19g d19g g19g s19g b19g nfet_06v0_dss w=10u l=0.6u
vd19g d19g 0 1.2 ac 0
vg19g g19g 0 0.5 ac 1
vs19g s19g 0 0 ac 0
vb19g b19g 0 -0.001 ac 0
x19s d19s g19s s19s b19s nfet_06v0_dss w=10u l=0.6u
vd19s d19s 0 1.2 ac 0
vg19s g19s 0 0.5 ac 0
vs19s s19s 0 0 ac 1
vb19s b19s 0 -0.001 ac 0
x19b d19b g19b s19b b19b nfet_06v0_dss w=10u l=0.6u
vd19b d19b 0 1.2 ac 0
vg19b g19b 0 0.5 ac 0
vs19b s19b 0 0 ac 0
vb19b b19b 0 -0.001 ac 1
* device x20 nfet_06v0_dss -0.6 1.2 -1
x20d d20d g20d s20d b20d nfet_06v0_dss w=10u l=0.6u
vd20d d20d 0 -0.6 ac 1
vg20d g20d 0 1.2 ac 0
vs20d s20d 0 0 ac 0
vb20d b20d 0 -1 ac 0
x20g d20g g20g s20g b20g nfet_06v0_dss w=10u l=0.6u
vd20g d20g 0 -0.6 ac 0
vg20g g20g 0 1.2 ac 1
vs20g s20g 0 0 ac 0
vb20g b20g 0 -1 ac 0
x20s d20s g20s s20s b20s nfet_06v0_dss w=10u l=0.6u
vd20s d20s 0 -0.6 ac 0
vg20s g20s 0 1.2 ac 0
vs20s s20s 0 0 ac 1
vb20s b20s 0 -1 ac 0
x20b d20b g20b s20b b20b nfet_06v0_dss w=10u l=0.6u
vd20b d20b 0 -0.6 ac 0
vg20b g20b 0 1.2 ac 0
vs20b s20b 0 0 ac 0
vb20b b20b 0 -1 ac 1
* device x21 nfet_06v0_dss -1.2 1.8 -1.5
x21d d21d g21d s21d b21d nfet_06v0_dss w=10u l=0.6u
vd21d d21d 0 -1.2 ac 1
vg21d g21d 0 1.8 ac 0
vs21d s21d 0 0 ac 0
vb21d b21d 0 -1.5 ac 0
x21g d21g g21g s21g b21g nfet_06v0_dss w=10u l=0.6u
vd21g d21g 0 -1.2 ac 0
vg21g g21g 0 1.8 ac 1
vs21g s21g 0 0 ac 0
vb21g b21g 0 -1.5 ac 0
x21s d21s g21s s21s b21s nfet_06v0_dss w=10u l=0.6u
vd21s d21s 0 -1.2 ac 0
vg21s g21s 0 1.8 ac 0
vs21s s21s 0 0 ac 1
vb21s b21s 0 -1.5 ac 0
x21b d21b g21b s21b b21b nfet_06v0_dss w=10u l=0.6u
vd21b d21b 0 -1.2 ac 0
vg21b g21b 0 1.8 ac 0
vs21b s21b 0 0 ac 0
vb21b b21b 0 -1.5 ac 1
* device x22 pfet_06v0_dss -0.05 -1.2 0.001
x22d d22d g22d s22d b22d pfet_06v0_dss w=10u l=0.5u
vd22d d22d 0 -0.05 ac 1
vg22d g22d 0 -1.2 ac 0
vs22d s22d 0 0 ac 0
vb22d b22d 0 0.001 ac 0
x22g d22g g22g s22g b22g pfet_06v0_dss w=10u l=0.5u
vd22g d22g 0 -0.05 ac 0
vg22g g22g 0 -1.2 ac 1
vs22g s22g 0 0 ac 0
vb22g b22g 0 0.001 ac 0
x22s d22s g22s s22s b22s pfet_06v0_dss w=10u l=0.5u
vd22s d22s 0 -0.05 ac 0
vg22s g22s 0 -1.2 ac 0
vs22s s22s 0 0 ac 1
vb22s b22s 0 0.001 ac 0
x22b d22b g22b s22b b22b pfet_06v0_dss w=10u l=0.5u
vd22b d22b 0 -0.05 ac 0
vg22b g22b 0 -1.2 ac 0
vs22b s22b 0 0 ac 0
vb22b b22b 0 0.001 ac 1
* device x23 pfet_06v0_dss -0.6 -0.9 0.5
x23d d23d g23d s23d b23d pfet_06v0_dss w=10u l=0.5u
vd23d d23d 0 -0.6 ac 1
vg23d g23d 0 -0.9 ac 0
vs23d s23d 0 0 ac 0
vb23d b23d 0 0.5 ac 0
x23g d23g g23g s23g b23g pfet_06v0_dss w=10u l=0.5u
vd23g d23g 0 -0.6 ac 0
vg23g g23g 0 -0.9 ac 1
vs23g s23g 0 0 ac 0
vb23g b23g 0 0.5 ac 0
x23s d23s g23s s23s b23s pfet_06v0_dss w=10u l=0.5u
vd23s d23s 0 -0.6 ac 0
vg23s g23s 0 -0.9 ac 0
vs23s s23s 0 0 ac 1
vb23s b23s 0 0.5 ac 0
x23b d23b g23b s23b b23b pfet_06v0_dss w=10u l=0.5u
vd23b d23b 0 -0.6 ac 0
vg23b g23b 0 -0.9 ac 0
vs23b s23b 0 0 ac 0
vb23b b23b 0 0.5 ac 1
* device x24 pfet_06v0_dss -1.8 -1.2 0.001
x24d d24d g24d s24d b24d pfet_06v0_dss w=10u l=0.5u
vd24d d24d 0 -1.8 ac 1
vg24d g24d 0 -1.2 ac 0
vs24d s24d 0 0 ac 0
vb24d b24d 0 0.001 ac 0
x24g d24g g24g s24g b24g pfet_06v0_dss w=10u l=0.5u
vd24g d24g 0 -1.8 ac 0
vg24g g24g 0 -1.2 ac 1
vs24g s24g 0 0 ac 0
vb24g b24g 0 0.001 ac 0
x24s d24s g24s s24s b24s pfet_06v0_dss w=10u l=0.5u
vd24s d24s 0 -1.8 ac 0
vg24s g24s 0 -1.2 ac 0
vs24s s24s 0 0 ac 1
vb24s b24s 0 0.001 ac 0
x24b d24b g24b s24b b24b pfet_06v0_dss w=10u l=0.5u
vd24b d24b 0 -1.8 ac 0
vg24b g24b 0 -1.2 ac 0
vs24b s24b 0 0 ac 0
vb24b b24b 0 0.001 ac 1
* device x25 pfet_06v0_dss -1.8 -1.8 0.9
x25d d25d g25d s25d b25d pfet_06v0_dss w=10u l=0.5u
vd25d d25d 0 -1.8 ac 1
vg25d g25d 0 -1.8 ac 0
vs25d s25d 0 0 ac 0
vb25d b25d 0 0.9 ac 0
x25g d25g g25g s25g b25g pfet_06v0_dss w=10u l=0.5u
vd25g d25g 0 -1.8 ac 0
vg25g g25g 0 -1.8 ac 1
vs25g s25g 0 0 ac 0
vb25g b25g 0 0.9 ac 0
x25s d25s g25s s25s b25s pfet_06v0_dss w=10u l=0.5u
vd25s d25s 0 -1.8 ac 0
vg25s g25s 0 -1.8 ac 0
vs25s s25s 0 0 ac 1
vb25s b25s 0 0.9 ac 0
x25b d25b g25b s25b b25b pfet_06v0_dss w=10u l=0.5u
vd25b d25b 0 -1.8 ac 0
vg25b g25b 0 -1.8 ac 0
vs25b s25b 0 0 ac 0
vb25b b25b 0 0.9 ac 1
* device x26 pfet_06v0_dss -1.2 -0.5 0.001
x26d d26d g26d s26d b26d pfet_06v0_dss w=10u l=0.5u
vd26d d26d 0 -1.2 ac 1
vg26d g26d 0 -0.5 ac 0
vs26d s26d 0 0 ac 0
vb26d b26d 0 0.001 ac 0
x26g d26g g26g s26g b26g pfet_06v0_dss w=10u l=0.5u
vd26g d26g 0 -1.2 ac 0
vg26g g26g 0 -0.5 ac 1
vs26g s26g 0 0 ac 0
vb26g b26g 0 0.001 ac 0
x26s d26s g26s s26s b26s pfet_06v0_dss w=10u l=0.5u
vd26s d26s 0 -1.2 ac 0
vg26s g26s 0 -0.5 ac 0
vs26s s26s 0 0 ac 1
vb26s b26s 0 0.001 ac 0
x26b d26b g26b s26b b26b pfet_06v0_dss w=10u l=0.5u
vd26b d26b 0 -1.2 ac 0
vg26b g26b 0 -0.5 ac 0
vs26b s26b 0 0 ac 0
vb26b b26b 0 0.001 ac 1
* device x27 pfet_06v0_dss 0.6 -1.2 1
x27d d27d g27d s27d b27d pfet_06v0_dss w=10u l=0.5u
vd27d d27d 0 0.6 ac 1
vg27d g27d 0 -1.2 ac 0
vs27d s27d 0 0 ac 0
vb27d b27d 0 1 ac 0
x27g d27g g27g s27g b27g pfet_06v0_dss w=10u l=0.5u
vd27g d27g 0 0.6 ac 0
vg27g g27g 0 -1.2 ac 1
vs27g s27g 0 0 ac 0
vb27g b27g 0 1 ac 0
x27s d27s g27s s27s b27s pfet_06v0_dss w=10u l=0.5u
vd27s d27s 0 0.6 ac 0
vg27s g27s 0 -1.2 ac 0
vs27s s27s 0 0 ac 1
vb27s b27s 0 1 ac 0
x27b d27b g27b s27b b27b pfet_06v0_dss w=10u l=0.5u
vd27b d27b 0 0.6 ac 0
vg27b g27b 0 -1.2 ac 0
vs27b s27b 0 0 ac 0
vb27b b27b 0 1 ac 1
* device x28 pfet_06v0_dss 1.2 -1.8 1.5
x28d d28d g28d s28d b28d pfet_06v0_dss w=10u l=0.5u
vd28d d28d 0 1.2 ac 1
vg28d g28d 0 -1.8 ac 0
vs28d s28d 0 0 ac 0
vb28d b28d 0 1.5 ac 0
x28g d28g g28g s28g b28g pfet_06v0_dss w=10u l=0.5u
vd28g d28g 0 1.2 ac 0
vg28g g28g 0 -1.8 ac 1
vs28g s28g 0 0 ac 0
vb28g b28g 0 1.5 ac 0
x28s d28s g28s s28s b28s pfet_06v0_dss w=10u l=0.5u
vd28s d28s 0 1.2 ac 0
vg28s g28s 0 -1.8 ac 0
vs28s s28s 0 0 ac 1
vb28s b28s 0 1.5 ac 0
x28b d28b g28b s28b b28b pfet_06v0_dss w=10u l=0.5u
vd28b d28b 0 1.2 ac 0
vg28b g28b 0 -1.8 ac 0
vs28b s28b 0 0 ac 0
vb28b b28b 0 1.5 ac 1
.end
