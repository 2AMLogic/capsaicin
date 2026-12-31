* The FETs of the pinned sky130 RF cells with a node inside: the voltages
* of their wrappers' terminals and their intrinsic biases, at DC.
* reltol: 1e-3
* ngbehavior: hsa
* open diode: sky130_fd_pr__nfet_20v0_nvt dndrain2
.lib "$CAPSAICIN_PDK_SKY130/models/sky130.lib.spice" tt
.include "$CAPSAICIN_PDK_SKY130/cells/nfet_20v0/sky130_fd_pr__nfet_20v0__tt_discrete.corner.spice"
.include "$CAPSAICIN_PDK_SKY130/cells/nfet_20v0_nvt/sky130_fd_pr__nfet_20v0_nvt__tt_discrete.corner.spice"
.temp 27
* device x1 sky130_fd_pr__rf_nfet_01v8_lvt_aF02W0p42L0p15
x1 n1_d n1_g n1_s n1_b sky130_fd_pr__rf_nfet_01v8_lvt_aF02W0p42L0p15
vn1_d n1_d 0 0.6
vn1_g n1_g 0 0.9
vn1_s n1_s 0 0
vn1_b n1_b 0 -0.5
* device x2 sky130_fd_pr__rf_nfet_01v8_lvt_aF02W0p42L0p15
x2 n2_d n2_g n2_s n2_b sky130_fd_pr__rf_nfet_01v8_lvt_aF02W0p42L0p15
vn2_d n2_d 0 -0.6
vn2_g n2_g 0 1.2
vn2_s n2_s 0 0
vn2_b n2_b 0 -1
* device x3 sky130_fd_pr__rf_nfet_01v8_lvt_aF02W0p84L0p15
x3 n3_d n3_g n3_s n3_b sky130_fd_pr__rf_nfet_01v8_lvt_aF02W0p84L0p15
vn3_d n3_d 0 0.6
vn3_g n3_g 0 0.9
vn3_s n3_s 0 0
vn3_b n3_b 0 -0.5
* device x4 sky130_fd_pr__rf_nfet_01v8_lvt_aF02W0p84L0p15
x4 n4_d n4_g n4_s n4_b sky130_fd_pr__rf_nfet_01v8_lvt_aF02W0p84L0p15
vn4_d n4_d 0 -0.6
vn4_g n4_g 0 1.2
vn4_s n4_s 0 0
vn4_b n4_b 0 -1
* device x5 sky130_fd_pr__rf_nfet_01v8_lvt_aF02W3p00L0p15
x5 n5_d n5_g n5_s n5_b sky130_fd_pr__rf_nfet_01v8_lvt_aF02W3p00L0p15
vn5_d n5_d 0 0.6
vn5_g n5_g 0 0.9
vn5_s n5_s 0 0
vn5_b n5_b 0 -0.5
* device x6 sky130_fd_pr__rf_nfet_01v8_lvt_aF02W3p00L0p15
x6 n6_d n6_g n6_s n6_b sky130_fd_pr__rf_nfet_01v8_lvt_aF02W3p00L0p15
vn6_d n6_d 0 -0.6
vn6_g n6_g 0 1.2
vn6_s n6_s 0 0
vn6_b n6_b 0 -1
* device x7 sky130_fd_pr__rf_nfet_01v8_lvt_aF04W0p84L0p15
x7 n7_d n7_g n7_s n7_b sky130_fd_pr__rf_nfet_01v8_lvt_aF04W0p84L0p15
vn7_d n7_d 0 0.6
vn7_g n7_g 0 0.9
vn7_s n7_s 0 0
vn7_b n7_b 0 -0.5
* device x8 sky130_fd_pr__rf_nfet_01v8_lvt_aF04W0p84L0p15
x8 n8_d n8_g n8_s n8_b sky130_fd_pr__rf_nfet_01v8_lvt_aF04W0p84L0p15
vn8_d n8_d 0 -0.6
vn8_g n8_g 0 1.2
vn8_s n8_s 0 0
vn8_b n8_b 0 -1
* device x9 sky130_fd_pr__rf_nfet_01v8_lvt_aF04W3p00L0p15
x9 n9_d n9_g n9_s n9_b sky130_fd_pr__rf_nfet_01v8_lvt_aF04W3p00L0p15
vn9_d n9_d 0 0.6
vn9_g n9_g 0 0.9
vn9_s n9_s 0 0
vn9_b n9_b 0 -0.5
* device x10 sky130_fd_pr__rf_nfet_01v8_lvt_aF04W3p00L0p15
x10 n10_d n10_g n10_s n10_b sky130_fd_pr__rf_nfet_01v8_lvt_aF04W3p00L0p15
vn10_d n10_d 0 -0.6
vn10_g n10_g 0 1.2
vn10_s n10_s 0 0
vn10_b n10_b 0 -1
* device x11 sky130_fd_pr__rf_nfet_01v8_lvt_aF08W0p84L0p15
x11 n11_d n11_g n11_s n11_b sky130_fd_pr__rf_nfet_01v8_lvt_aF08W0p84L0p15
vn11_d n11_d 0 0.6
vn11_g n11_g 0 0.9
vn11_s n11_s 0 0
vn11_b n11_b 0 -0.5
* device x12 sky130_fd_pr__rf_nfet_01v8_lvt_aF08W0p84L0p15
x12 n12_d n12_g n12_s n12_b sky130_fd_pr__rf_nfet_01v8_lvt_aF08W0p84L0p15
vn12_d n12_d 0 -0.6
vn12_g n12_g 0 1.2
vn12_s n12_s 0 0
vn12_b n12_b 0 -1
* device x13 sky130_fd_pr__rf_nfet_01v8_lvt_aF08W3p00L0p15
x13 n13_d n13_g n13_s n13_b sky130_fd_pr__rf_nfet_01v8_lvt_aF08W3p00L0p15
vn13_d n13_d 0 0.6
vn13_g n13_g 0 0.9
vn13_s n13_s 0 0
vn13_b n13_b 0 -0.5
* device x14 sky130_fd_pr__rf_nfet_01v8_lvt_aF08W3p00L0p15
x14 n14_d n14_g n14_s n14_b sky130_fd_pr__rf_nfet_01v8_lvt_aF08W3p00L0p15
vn14_d n14_d 0 -0.6
vn14_g n14_g 0 1.2
vn14_s n14_s 0 0
vn14_b n14_b 0 -1
* device x15 sky130_fd_pr__rf_pfet_01v8_aF02W0p84L0p15
x15 n15_d n15_g n15_s n15_b sky130_fd_pr__rf_pfet_01v8_aF02W0p84L0p15
vn15_d n15_d 0 -0.6
vn15_g n15_g 0 -0.9
vn15_s n15_s 0 0
vn15_b n15_b 0 0.5
* device x16 sky130_fd_pr__rf_pfet_01v8_aF02W0p84L0p15
x16 n16_d n16_g n16_s n16_b sky130_fd_pr__rf_pfet_01v8_aF02W0p84L0p15
vn16_d n16_d 0 0.6
vn16_g n16_g 0 -1.2
vn16_s n16_s 0 0
vn16_b n16_b 0 1
* device x17 sky130_fd_pr__rf_pfet_01v8_aF02W1p68L0p15
x17 n17_d n17_g n17_s n17_b sky130_fd_pr__rf_pfet_01v8_aF02W1p68L0p15
vn17_d n17_d 0 -0.6
vn17_g n17_g 0 -0.9
vn17_s n17_s 0 0
vn17_b n17_b 0 0.5
* device x18 sky130_fd_pr__rf_pfet_01v8_aF02W1p68L0p15
x18 n18_d n18_g n18_s n18_b sky130_fd_pr__rf_pfet_01v8_aF02W1p68L0p15
vn18_d n18_d 0 0.6
vn18_g n18_g 0 -1.2
vn18_s n18_s 0 0
vn18_b n18_b 0 1
* device x19 sky130_fd_pr__rf_pfet_01v8_aF02W3p00L0p15
x19 n19_d n19_g n19_s n19_b sky130_fd_pr__rf_pfet_01v8_aF02W3p00L0p15
vn19_d n19_d 0 -0.6
vn19_g n19_g 0 -0.9
vn19_s n19_s 0 0
vn19_b n19_b 0 0.5
* device x20 sky130_fd_pr__rf_pfet_01v8_aF02W3p00L0p15
x20 n20_d n20_g n20_s n20_b sky130_fd_pr__rf_pfet_01v8_aF02W3p00L0p15
vn20_d n20_d 0 0.6
vn20_g n20_g 0 -1.2
vn20_s n20_s 0 0
vn20_b n20_b 0 1
* device x21 sky130_fd_pr__rf_pfet_01v8_aF02W5p00L0p15
x21 n21_d n21_g n21_s n21_b sky130_fd_pr__rf_pfet_01v8_aF02W5p00L0p15
vn21_d n21_d 0 -0.6
vn21_g n21_g 0 -0.9
vn21_s n21_s 0 0
vn21_b n21_b 0 0.5
* device x22 sky130_fd_pr__rf_pfet_01v8_aF02W5p00L0p15
x22 n22_d n22_g n22_s n22_b sky130_fd_pr__rf_pfet_01v8_aF02W5p00L0p15
vn22_d n22_d 0 0.6
vn22_g n22_g 0 -1.2
vn22_s n22_s 0 0
vn22_b n22_b 0 1
* device x23 sky130_fd_pr__rf_pfet_01v8_aF04W1p68L0p15
x23 n23_d n23_g n23_s n23_b sky130_fd_pr__rf_pfet_01v8_aF04W1p68L0p15
vn23_d n23_d 0 -0.6
vn23_g n23_g 0 -0.9
vn23_s n23_s 0 0
vn23_b n23_b 0 0.5
* device x24 sky130_fd_pr__rf_pfet_01v8_aF04W1p68L0p15
x24 n24_d n24_g n24_s n24_b sky130_fd_pr__rf_pfet_01v8_aF04W1p68L0p15
vn24_d n24_d 0 0.6
vn24_g n24_g 0 -1.2
vn24_s n24_s 0 0
vn24_b n24_b 0 1
* device x25 sky130_fd_pr__rf_pfet_01v8_mvt_aF02W0p84L0p15
x25 n25_d n25_g n25_s n25_b sky130_fd_pr__rf_pfet_01v8_mvt_aF02W0p84L0p15
vn25_d n25_d 0 -0.6
vn25_g n25_g 0 -0.9
vn25_s n25_s 0 0
vn25_b n25_b 0 0.5
* device x26 sky130_fd_pr__rf_pfet_01v8_mvt_aF02W0p84L0p15
x26 n26_d n26_g n26_s n26_b sky130_fd_pr__rf_pfet_01v8_mvt_aF02W0p84L0p15
vn26_d n26_d 0 0.6
vn26_g n26_g 0 -1.2
vn26_s n26_s 0 0
vn26_b n26_b 0 1
* device x27 sky130_fd_pr__rf_pfet_01v8_mvt_aF02W1p68L0p15
x27 n27_d n27_g n27_s n27_b sky130_fd_pr__rf_pfet_01v8_mvt_aF02W1p68L0p15
vn27_d n27_d 0 -0.6
vn27_g n27_g 0 -0.9
vn27_s n27_s 0 0
vn27_b n27_b 0 0.5
* device x28 sky130_fd_pr__rf_pfet_01v8_mvt_aF02W1p68L0p15
x28 n28_d n28_g n28_s n28_b sky130_fd_pr__rf_pfet_01v8_mvt_aF02W1p68L0p15
vn28_d n28_d 0 0.6
vn28_g n28_g 0 -1.2
vn28_s n28_s 0 0
vn28_b n28_b 0 1
* device x29 sky130_fd_pr__rf_pfet_01v8_mvt_aF04W1p68L0p15
x29 n29_d n29_g n29_s n29_b sky130_fd_pr__rf_pfet_01v8_mvt_aF04W1p68L0p15
vn29_d n29_d 0 -0.6
vn29_g n29_g 0 -0.9
vn29_s n29_s 0 0
vn29_b n29_b 0 0.5
* device x30 sky130_fd_pr__rf_pfet_01v8_mvt_aF04W1p68L0p15
x30 n30_d n30_g n30_s n30_b sky130_fd_pr__rf_pfet_01v8_mvt_aF04W1p68L0p15
vn30_d n30_d 0 0.6
vn30_g n30_g 0 -1.2
vn30_s n30_s 0 0
vn30_b n30_b 0 1
.end
