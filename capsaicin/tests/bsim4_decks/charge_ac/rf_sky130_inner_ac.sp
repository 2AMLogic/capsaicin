* The admittance of the pinned sky130 RF cells with a node inside, by AC
* analysis at 1 MHz and 1 GHz, and the operating point of each copy.
* reltol: 1e-3
* C[i][j] = -imag(i(v<i>)) / (2 pi f), G[i][j] = -real(i(v<i>)), port j driven.
* open diode: sky130_fd_pr__nfet_20v0_nvt dndrain2
.lib "$CAPSAICIN_PDK_SKY130/models/sky130.lib.spice" tt
.include "$CAPSAICIN_PDK_SKY130/cells/nfet_20v0/sky130_fd_pr__nfet_20v0__tt_discrete.corner.spice"
.include "$CAPSAICIN_PDK_SKY130/cells/nfet_20v0_nvt/sky130_fd_pr__nfet_20v0_nvt__tt_discrete.corner.spice"
.include "$CAPSAICIN_PDK_SKY130/cells/rf_nfet_01v8_lvt/sky130_fd_pr__rf_nfet_01v8_lvt_aM02W5p00L0p25.spice"
.include "$CAPSAICIN_PDK_SKY130/cells/rf_nfet_20v0_nvt_aup/sky130_fd_pr__rf_nfet_20v0_nvt_aup.spice"
.include "$CAPSAICIN_PDK_SKY130/cells/rf_nfet_20v0_zvt_withptap/sky130_fd_pr__rf_nfet_20v0_zvt_withptap.spice"
.include "$CAPSAICIN_PDK_SKY130/cells/rf_pfet_01v8/sky130_fd_pr__rf_pfet_01v8_mcM04W5p00L0p15.spice"
.temp 27
* device x1 sky130_fd_pr__rf_nfet_01v8_lvt_aM02W5p00L0p25
x1_0 n1_0_gate sky130_fd_pr__rf_nfet_01v8_lvt_aM02W5p00L0p25
vn1_0_gate n1_0_gate 0 0.9 ac 1
l1_0 x1_0.subs p1_0 1e12
vp1_0 p1_0 0 0.8901363691
* device x2 sky130_fd_pr__rf_nfet_01v8_lvt_aM02W5p00L0p25
x2_0 n2_0_gate sky130_fd_pr__rf_nfet_01v8_lvt_aM02W5p00L0p25
vn2_0_gate n2_0_gate 0 1.2 ac 1
l2_0 x2_0.subs p2_0 1e12
vp2_0 p2_0 0 1.186838818
* device x3 sky130_fd_pr__rf_nfet_20v0_nvt_aup
x3_0 n3_0_d n3_0_psub n3_0_s sky130_fd_pr__rf_nfet_20v0_nvt_aup
vn3_0_d n3_0_d 0 0.6 ac 1
vn3_0_psub n3_0_psub 0 -0.5 ac 0
vn3_0_s n3_0_s 0 0 ac 0
l3_0 x3_0.a_n900_n1000# p3_0 1e12
vp3_0 p3_0 0 -0.07275178637
x3_1 n3_1_d n3_1_psub n3_1_s sky130_fd_pr__rf_nfet_20v0_nvt_aup
vn3_1_d n3_1_d 0 0.6 ac 0
vn3_1_psub n3_1_psub 0 -0.5 ac 1
vn3_1_s n3_1_s 0 0 ac 0
l3_1 x3_1.a_n900_n1000# p3_1 1e12
vp3_1 p3_1 0 -0.07275178637
x3_2 n3_2_d n3_2_psub n3_2_s sky130_fd_pr__rf_nfet_20v0_nvt_aup
vn3_2_d n3_2_d 0 0.6 ac 0
vn3_2_psub n3_2_psub 0 -0.5 ac 0
vn3_2_s n3_2_s 0 0 ac 1
l3_2 x3_2.a_n900_n1000# p3_2 1e12
vp3_2 p3_2 0 -0.07275178637
* device x4 sky130_fd_pr__rf_nfet_20v0_nvt_aup
x4_0 n4_0_d n4_0_psub n4_0_s sky130_fd_pr__rf_nfet_20v0_nvt_aup
vn4_0_d n4_0_d 0 -0.6 ac 1
vn4_0_psub n4_0_psub 0 -1 ac 0
vn4_0_s n4_0_s 0 0 ac 0
l4_0 x4_0.a_n900_n1000# p4_0 1e12
vp4_0 p4_0 0 -0.6280204741
x4_1 n4_1_d n4_1_psub n4_1_s sky130_fd_pr__rf_nfet_20v0_nvt_aup
vn4_1_d n4_1_d 0 -0.6 ac 0
vn4_1_psub n4_1_psub 0 -1 ac 1
vn4_1_s n4_1_s 0 0 ac 0
l4_1 x4_1.a_n900_n1000# p4_1 1e12
vp4_1 p4_1 0 -0.6280204741
x4_2 n4_2_d n4_2_psub n4_2_s sky130_fd_pr__rf_nfet_20v0_nvt_aup
vn4_2_d n4_2_d 0 -0.6 ac 0
vn4_2_psub n4_2_psub 0 -1 ac 0
vn4_2_s n4_2_s 0 0 ac 1
l4_2 x4_2.a_n900_n1000# p4_2 1e12
vp4_2 p4_2 0 -0.6280204741
* device x5 sky130_fd_pr__rf_nfet_20v0_zvt_withptap
x5_0 n5_0_d n5_0_psub n5_0_s sky130_fd_pr__rf_nfet_20v0_zvt_withptap
vn5_0_d n5_0_d 0 0.6 ac 1
vn5_0_psub n5_0_psub 0 -0.5 ac 0
vn5_0_s n5_0_s 0 0 ac 0
l5_0 x5_0.a_n1600_n800# p5_0 1e12
vp5_0 p5_0 0 -0.07275178637
x5_1 n5_1_d n5_1_psub n5_1_s sky130_fd_pr__rf_nfet_20v0_zvt_withptap
vn5_1_d n5_1_d 0 0.6 ac 0
vn5_1_psub n5_1_psub 0 -0.5 ac 1
vn5_1_s n5_1_s 0 0 ac 0
l5_1 x5_1.a_n1600_n800# p5_1 1e12
vp5_1 p5_1 0 -0.07275178637
x5_2 n5_2_d n5_2_psub n5_2_s sky130_fd_pr__rf_nfet_20v0_zvt_withptap
vn5_2_d n5_2_d 0 0.6 ac 0
vn5_2_psub n5_2_psub 0 -0.5 ac 0
vn5_2_s n5_2_s 0 0 ac 1
l5_2 x5_2.a_n1600_n800# p5_2 1e12
vp5_2 p5_2 0 -0.07275178637
* device x6 sky130_fd_pr__rf_nfet_20v0_zvt_withptap
x6_0 n6_0_d n6_0_psub n6_0_s sky130_fd_pr__rf_nfet_20v0_zvt_withptap
vn6_0_d n6_0_d 0 -0.6 ac 1
vn6_0_psub n6_0_psub 0 -1 ac 0
vn6_0_s n6_0_s 0 0 ac 0
l6_0 x6_0.a_n1600_n800# p6_0 1e12
vp6_0 p6_0 0 -0.6280204741
x6_1 n6_1_d n6_1_psub n6_1_s sky130_fd_pr__rf_nfet_20v0_zvt_withptap
vn6_1_d n6_1_d 0 -0.6 ac 0
vn6_1_psub n6_1_psub 0 -1 ac 1
vn6_1_s n6_1_s 0 0 ac 0
l6_1 x6_1.a_n1600_n800# p6_1 1e12
vp6_1 p6_1 0 -0.6280204741
x6_2 n6_2_d n6_2_psub n6_2_s sky130_fd_pr__rf_nfet_20v0_zvt_withptap
vn6_2_d n6_2_d 0 -0.6 ac 0
vn6_2_psub n6_2_psub 0 -1 ac 0
vn6_2_s n6_2_s 0 0 ac 1
l6_2 x6_2.a_n1600_n800# p6_2 1e12
vp6_2 p6_2 0 -0.6280204741
* device x7 sky130_fd_pr__rf_pfet_01v8_mcM04W5p00L0p15
x7_0 n7_0_drain n7_0_gate n7_0_source n7_0_bulk sky130_fd_pr__rf_pfet_01v8_mcM04W5p00L0p15
vn7_0_drain n7_0_drain 0 -0.6 ac 1
vn7_0_gate n7_0_gate 0 -0.9 ac 0
vn7_0_source n7_0_source 0 0 ac 0
vn7_0_bulk n7_0_bulk 0 0.5 ac 0
l7_0 x7_0.w_n10_0# p7_0 1e12
vp7_0 p7_0 0 -0.2602326489
x7_1 n7_1_drain n7_1_gate n7_1_source n7_1_bulk sky130_fd_pr__rf_pfet_01v8_mcM04W5p00L0p15
vn7_1_drain n7_1_drain 0 -0.6 ac 0
vn7_1_gate n7_1_gate 0 -0.9 ac 1
vn7_1_source n7_1_source 0 0 ac 0
vn7_1_bulk n7_1_bulk 0 0.5 ac 0
l7_1 x7_1.w_n10_0# p7_1 1e12
vp7_1 p7_1 0 -0.2602326489
x7_2 n7_2_drain n7_2_gate n7_2_source n7_2_bulk sky130_fd_pr__rf_pfet_01v8_mcM04W5p00L0p15
vn7_2_drain n7_2_drain 0 -0.6 ac 0
vn7_2_gate n7_2_gate 0 -0.9 ac 0
vn7_2_source n7_2_source 0 0 ac 1
vn7_2_bulk n7_2_bulk 0 0.5 ac 0
l7_2 x7_2.w_n10_0# p7_2 1e12
vp7_2 p7_2 0 -0.2602326489
x7_3 n7_3_drain n7_3_gate n7_3_source n7_3_bulk sky130_fd_pr__rf_pfet_01v8_mcM04W5p00L0p15
vn7_3_drain n7_3_drain 0 -0.6 ac 0
vn7_3_gate n7_3_gate 0 -0.9 ac 0
vn7_3_source n7_3_source 0 0 ac 0
vn7_3_bulk n7_3_bulk 0 0.5 ac 1
l7_3 x7_3.w_n10_0# p7_3 1e12
vp7_3 p7_3 0 -0.2602326489
* device x8 sky130_fd_pr__rf_pfet_01v8_mcM04W5p00L0p15
x8_0 n8_0_drain n8_0_gate n8_0_source n8_0_bulk sky130_fd_pr__rf_pfet_01v8_mcM04W5p00L0p15
vn8_0_drain n8_0_drain 0 0.6 ac 1
vn8_0_gate n8_0_gate 0 -1.2 ac 0
vn8_0_source n8_0_source 0 0 ac 0
vn8_0_bulk n8_0_bulk 0 1 ac 0
l8_0 x8_0.w_n10_0# p8_0 1e12
vp8_0 p8_0 0 0.3398367531
x8_1 n8_1_drain n8_1_gate n8_1_source n8_1_bulk sky130_fd_pr__rf_pfet_01v8_mcM04W5p00L0p15
vn8_1_drain n8_1_drain 0 0.6 ac 0
vn8_1_gate n8_1_gate 0 -1.2 ac 1
vn8_1_source n8_1_source 0 0 ac 0
vn8_1_bulk n8_1_bulk 0 1 ac 0
l8_1 x8_1.w_n10_0# p8_1 1e12
vp8_1 p8_1 0 0.3398367531
x8_2 n8_2_drain n8_2_gate n8_2_source n8_2_bulk sky130_fd_pr__rf_pfet_01v8_mcM04W5p00L0p15
vn8_2_drain n8_2_drain 0 0.6 ac 0
vn8_2_gate n8_2_gate 0 -1.2 ac 0
vn8_2_source n8_2_source 0 0 ac 1
vn8_2_bulk n8_2_bulk 0 1 ac 0
l8_2 x8_2.w_n10_0# p8_2 1e12
vp8_2 p8_2 0 0.3398367531
x8_3 n8_3_drain n8_3_gate n8_3_source n8_3_bulk sky130_fd_pr__rf_pfet_01v8_mcM04W5p00L0p15
vn8_3_drain n8_3_drain 0 0.6 ac 0
vn8_3_gate n8_3_gate 0 -1.2 ac 0
vn8_3_source n8_3_source 0 0 ac 0
vn8_3_bulk n8_3_bulk 0 1 ac 1
l8_3 x8_3.w_n10_0# p8_3 1e12
vp8_3 p8_3 0 0.3398367531
.end
