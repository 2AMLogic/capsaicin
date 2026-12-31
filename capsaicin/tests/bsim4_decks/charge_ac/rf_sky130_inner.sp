* The FETs of the pinned sky130 RF cells with a node inside: the voltages
* of their wrappers' terminals and their intrinsic biases, at DC.
* reltol: 1e-3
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
x1 n1_gate sky130_fd_pr__rf_nfet_01v8_lvt_aM02W5p00L0p25
vn1_gate n1_gate 0 0.9
* device x2 sky130_fd_pr__rf_nfet_01v8_lvt_aM02W5p00L0p25
x2 n2_gate sky130_fd_pr__rf_nfet_01v8_lvt_aM02W5p00L0p25
vn2_gate n2_gate 0 1.2
* device x3 sky130_fd_pr__rf_nfet_20v0_nvt_aup
x3 n3_d n3_psub n3_s sky130_fd_pr__rf_nfet_20v0_nvt_aup
vn3_d n3_d 0 0.6
vn3_psub n3_psub 0 -0.5
vn3_s n3_s 0 0
* device x4 sky130_fd_pr__rf_nfet_20v0_nvt_aup
x4 n4_d n4_psub n4_s sky130_fd_pr__rf_nfet_20v0_nvt_aup
vn4_d n4_d 0 -0.6
vn4_psub n4_psub 0 -1
vn4_s n4_s 0 0
* device x5 sky130_fd_pr__rf_nfet_20v0_zvt_withptap
x5 n5_d n5_psub n5_s sky130_fd_pr__rf_nfet_20v0_zvt_withptap
vn5_d n5_d 0 0.6
vn5_psub n5_psub 0 -0.5
vn5_s n5_s 0 0
* device x6 sky130_fd_pr__rf_nfet_20v0_zvt_withptap
x6 n6_d n6_psub n6_s sky130_fd_pr__rf_nfet_20v0_zvt_withptap
vn6_d n6_d 0 -0.6
vn6_psub n6_psub 0 -1
vn6_s n6_s 0 0
* device x7 sky130_fd_pr__rf_pfet_01v8_mcM04W5p00L0p15
x7 n7_drain n7_gate n7_source n7_bulk sky130_fd_pr__rf_pfet_01v8_mcM04W5p00L0p15
vn7_drain n7_drain 0 -0.6
vn7_gate n7_gate 0 -0.9
vn7_source n7_source 0 0
vn7_bulk n7_bulk 0 0.5
* device x8 sky130_fd_pr__rf_pfet_01v8_mcM04W5p00L0p15
x8 n8_drain n8_gate n8_source n8_bulk sky130_fd_pr__rf_pfet_01v8_mcM04W5p00L0p15
vn8_drain n8_drain 0 0.6
vn8_gate n8_gate 0 -1.2
vn8_source n8_source 0 0
vn8_bulk n8_bulk 0 1
.end
