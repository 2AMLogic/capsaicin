* BSIM4.5.0 body dependence of the source/drain resistance (5.3.2, rdsmod 0): `prwb` beside
* `rdsw`, with and without the gate dependence `prwg`, at reverse and forward body bias, at two
* gate biases and in the linear and the saturated region, with the width exponent `wr`, on
* several fingers and on a p-channel card. `vsat = 8e4 m/s` makes `Vdsat` sensitive to the
* resistance; `Vdsat`, the current and all three conductances are held, so the body derivative
* of the resistance reaches `gmbs` and `gds`.
.model base nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdswmin=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 rdsw=200 prwb=0
.model up nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdswmin=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 rdsw=200 prwb=0.3
.model down nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdswmin=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 rdsw=200 prwb=-0.3
.model gate nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdswmin=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 rdsw=200 prwb=0 prwg=0.5
.model gate_up nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdswmin=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 rdsw=200 prwb=0.3 prwg=0.5
.model gate_down nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdswmin=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 rdsw=200 prwb=-0.3 prwg=0.5
.model wide_gate_up nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdswmin=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 rdsw=200 prwb=0.3 prwg=2
.model wr_up nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdswmin=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 rdsw=200 prwb=0.3 wr=0.5
.model finger_up nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdswmin=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 rdsw=200 prwb=0.3
.model p_up pmos level=54 version=4.5 vth0=-0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdswmin=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 rdsw=200 prwb=0.3
.model p_base pmos level=54 version=4.5 vth0=-0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdswmin=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 rdsw=200 prwb=0
* observe: @m1[vdsat] @m1[id] @m1[gm] @m1[gds] @m1[gmbs] @m2[vdsat] @m2[id] @m2[gm] @m2[gds] @m2[gmbs] @m3[vdsat] @m3[id] @m3[gm] @m3[gds] @m3[gmbs] @m4[vdsat] @m4[id] @m4[gm] @m4[gds] @m4[gmbs] @m5[vdsat] @m5[id] @m5[gm] @m5[gds] @m5[gmbs] @m6[vdsat] @m6[id] @m6[gm] @m6[gds] @m6[gmbs] @m7[vdsat] @m7[id] @m7[gm] @m7[gds] @m7[gmbs] @m8[vdsat] @m8[id] @m8[gm] @m8[gds] @m8[gmbs] @m9[vdsat] @m9[id] @m9[gm] @m9[gds] @m9[gmbs] @m10[vdsat] @m10[id] @m10[gm] @m10[gds] @m10[gmbs] @m11[vdsat] @m11[id] @m11[gm] @m11[gds] @m11[gmbs] @m12[vdsat] @m12[id] @m12[gm] @m12[gds] @m12[gmbs] @m13[vdsat] @m13[id] @m13[gm] @m13[gds] @m13[gmbs] @m14[vdsat] @m14[id] @m14[gm] @m14[gds] @m14[gmbs] @m15[vdsat] @m15[id] @m15[gm] @m15[gds] @m15[gmbs] @m16[vdsat] @m16[id] @m16[gm] @m16[gds] @m16[gmbs] @m17[vdsat] @m17[id] @m17[gm] @m17[gds] @m17[gmbs] @m18[vdsat] @m18[id] @m18[gm] @m18[gds] @m18[gmbs] @m19[vdsat] @m19[id] @m19[gm] @m19[gds] @m19[gmbs] @m20[vdsat] @m20[id] @m20[gm] @m20[gds] @m20[gmbs] @m21[vdsat] @m21[id] @m21[gm] @m21[gds] @m21[gmbs] @m22[vdsat] @m22[id] @m22[gm] @m22[gds] @m22[gmbs] @m23[vdsat] @m23[id] @m23[gm] @m23[gds] @m23[gmbs] @m24[vdsat] @m24[id] @m24[gm] @m24[gds] @m24[gmbs] @m25[vdsat] @m25[id] @m25[gm] @m25[gds] @m25[gmbs] @m26[vdsat] @m26[id] @m26[gm] @m26[gds] @m26[gmbs] @m27[vdsat] @m27[id] @m27[gm] @m27[gds] @m27[gmbs] @m28[vdsat] @m28[id] @m28[gm] @m28[gds] @m28[gmbs] @m29[vdsat] @m29[id] @m29[gm] @m29[gds] @m29[gmbs] @m30[vdsat] @m30[id] @m30[gm] @m30[gds] @m30[gmbs] @m31[vdsat] @m31[id] @m31[gm] @m31[gds] @m31[gmbs] @m32[vdsat] @m32[id] @m32[gm] @m32[gds] @m32[gmbs] @m33[vdsat] @m33[id] @m33[gm] @m33[gds] @m33[gmbs] @m34[vdsat] @m34[id] @m34[gm] @m34[gds] @m34[gmbs] @m35[vdsat] @m35[id] @m35[gm] @m35[gds] @m35[gmbs] @m36[vdsat] @m36[id] @m36[gm] @m36[gds] @m36[gmbs] @m37[vdsat] @m37[id] @m37[gm] @m37[gds] @m37[gmbs] @m38[vdsat] @m38[id] @m38[gm] @m38[gds] @m38[gmbs] @m39[vdsat] @m39[id] @m39[gm] @m39[gds] @m39[gmbs] @m40[vdsat] @m40[id] @m40[gm] @m40[gds] @m40[gmbs] @m41[vdsat] @m41[id] @m41[gm] @m41[gds] @m41[gmbs] @m42[vdsat] @m42[id] @m42[gm] @m42[gds] @m42[gmbs] @m43[vdsat] @m43[id] @m43[gm] @m43[gds] @m43[gmbs] @m44[vdsat] @m44[id] @m44[gm] @m44[gds] @m44[gmbs] @m45[vdsat] @m45[id] @m45[gm] @m45[gds] @m45[gmbs] @m46[vdsat] @m46[id] @m46[gm] @m46[gds] @m46[gmbs] @m47[vdsat] @m47[id] @m47[gm] @m47[gds] @m47[gmbs] @m48[vdsat] @m48[id] @m48[gm] @m48[gds] @m48[gmbs] @m49[vdsat] @m49[id] @m49[gm] @m49[gds] @m49[gmbs] @m50[vdsat] @m50[id] @m50[gm] @m50[gds] @m50[gmbs] @m51[vdsat] @m51[id] @m51[gm] @m51[gds] @m51[gmbs] @m52[vdsat] @m52[id] @m52[gm] @m52[gds] @m52[gmbs] @m53[vdsat] @m53[id] @m53[gm] @m53[gds] @m53[gmbs] @m54[vdsat] @m54[id] @m54[gm] @m54[gds] @m54[gmbs] @m55[vdsat] @m55[id] @m55[gm] @m55[gds] @m55[gmbs]
* reltol: 2e-4
m1 d1 g1 0 b1 base w=10u l=1u
vd1 d1 0 3
vg1 g1 0 1.5
vb1 b1 0 0
m2 d2 g2 0 b2 base w=10u l=1u
vd2 d2 0 3
vg2 g2 0 1.5
vb2 b2 0 -0.3
m3 d3 g3 0 b3 base w=10u l=1u
vd3 d3 0 3
vg3 g3 0 1.5
vb3 b3 0 -0.6
m4 d4 g4 0 b4 base w=10u l=1u
vd4 d4 0 3
vg4 g4 0 1.5
vb4 b4 0 -1.2
m5 d5 g5 0 b5 base w=10u l=1u
vd5 d5 0 3
vg5 g5 0 1.5
vb5 b5 0 0.3
m6 d6 g6 0 b6 base w=10u l=1u
vd6 d6 0 3
vg6 g6 0 1.5
vb6 b6 0 0.6
m7 d7 g7 0 b7 base w=10u l=1u
vd7 d7 0 0.5
vg7 g7 0 1.5
vb7 b7 0 -0.6
m8 d8 g8 0 b8 base w=10u l=1u
vd8 d8 0 3
vg8 g8 0 0.8
vb8 b8 0 0.6
m9 d9 g9 0 b9 up w=10u l=1u
vd9 d9 0 3
vg9 g9 0 1.5
vb9 b9 0 0
m10 d10 g10 0 b10 up w=10u l=1u
vd10 d10 0 3
vg10 g10 0 1.5
vb10 b10 0 -0.3
m11 d11 g11 0 b11 up w=10u l=1u
vd11 d11 0 3
vg11 g11 0 1.5
vb11 b11 0 -0.6
m12 d12 g12 0 b12 up w=10u l=1u
vd12 d12 0 3
vg12 g12 0 1.5
vb12 b12 0 -1.2
m13 d13 g13 0 b13 up w=10u l=1u
vd13 d13 0 3
vg13 g13 0 1.5
vb13 b13 0 0.3
m14 d14 g14 0 b14 up w=10u l=1u
vd14 d14 0 3
vg14 g14 0 1.5
vb14 b14 0 0.6
m15 d15 g15 0 b15 up w=10u l=1u
vd15 d15 0 0.5
vg15 g15 0 1.5
vb15 b15 0 -0.6
m16 d16 g16 0 b16 up w=10u l=1u
vd16 d16 0 3
vg16 g16 0 0.8
vb16 b16 0 0.6
m17 d17 g17 0 b17 down w=10u l=1u
vd17 d17 0 3
vg17 g17 0 1.5
vb17 b17 0 0
m18 d18 g18 0 b18 down w=10u l=1u
vd18 d18 0 3
vg18 g18 0 1.5
vb18 b18 0 -0.3
m19 d19 g19 0 b19 down w=10u l=1u
vd19 d19 0 3
vg19 g19 0 1.5
vb19 b19 0 -0.6
m20 d20 g20 0 b20 down w=10u l=1u
vd20 d20 0 3
vg20 g20 0 1.5
vb20 b20 0 -1.2
m21 d21 g21 0 b21 down w=10u l=1u
vd21 d21 0 3
vg21 g21 0 1.5
vb21 b21 0 0.3
m22 d22 g22 0 b22 down w=10u l=1u
vd22 d22 0 3
vg22 g22 0 1.5
vb22 b22 0 0.6
m23 d23 g23 0 b23 down w=10u l=1u
vd23 d23 0 0.5
vg23 g23 0 1.5
vb23 b23 0 -0.6
m24 d24 g24 0 b24 down w=10u l=1u
vd24 d24 0 3
vg24 g24 0 0.8
vb24 b24 0 0.6
m25 d25 g25 0 b25 gate w=10u l=1u
vd25 d25 0 3
vg25 g25 0 1.5
vb25 b25 0 -0.3
m26 d26 g26 0 b26 gate w=10u l=1u
vd26 d26 0 3
vg26 g26 0 1.5
vb26 b26 0 0.3
m27 d27 g27 0 b27 gate w=10u l=1u
vd27 d27 0 0.5
vg27 g27 0 1.5
vb27 b27 0 0.3
m28 d28 g28 0 b28 gate w=10u l=1u
vd28 d28 0 3
vg28 g28 0 0.8
vb28 b28 0 -0.3
m29 d29 g29 0 b29 gate_up w=10u l=1u
vd29 d29 0 3
vg29 g29 0 1.5
vb29 b29 0 -0.3
m30 d30 g30 0 b30 gate_up w=10u l=1u
vd30 d30 0 3
vg30 g30 0 1.5
vb30 b30 0 0.3
m31 d31 g31 0 b31 gate_up w=10u l=1u
vd31 d31 0 0.5
vg31 g31 0 1.5
vb31 b31 0 0.3
m32 d32 g32 0 b32 gate_up w=10u l=1u
vd32 d32 0 3
vg32 g32 0 0.8
vb32 b32 0 -0.3
m33 d33 g33 0 b33 gate_down w=10u l=1u
vd33 d33 0 3
vg33 g33 0 1.5
vb33 b33 0 -0.3
m34 d34 g34 0 b34 gate_down w=10u l=1u
vd34 d34 0 3
vg34 g34 0 1.5
vb34 b34 0 0.3
m35 d35 g35 0 b35 gate_down w=10u l=1u
vd35 d35 0 0.5
vg35 g35 0 1.5
vb35 b35 0 0.3
m36 d36 g36 0 b36 gate_down w=10u l=1u
vd36 d36 0 3
vg36 g36 0 0.8
vb36 b36 0 -0.3
m37 d37 g37 0 b37 wide_gate_up w=10u l=1u
vd37 d37 0 3
vg37 g37 0 1.5
vb37 b37 0 -0.3
m38 d38 g38 0 b38 wide_gate_up w=10u l=1u
vd38 d38 0 3
vg38 g38 0 1.5
vb38 b38 0 0.3
m39 d39 g39 0 b39 wide_gate_up w=10u l=1u
vd39 d39 0 3
vg39 g39 0 0.8
vb39 b39 0 -0.3
m40 d40 g40 0 b40 wr_up w=10u l=1u
vd40 d40 0 3
vg40 g40 0 1.5
vb40 b40 0 -0.3
m41 d41 g41 0 b41 wr_up w=10u l=1u
vd41 d41 0 3
vg41 g41 0 1.5
vb41 b41 0 0.3
m42 d42 g42 0 b42 wr_up w=10u l=1u
vd42 d42 0 3
vg42 g42 0 0.8
vb42 b42 0 0.6
m43 d43 g43 0 b43 finger_up w=1u l=1u nf=2
vd43 d43 0 3
vg43 g43 0 1.5
vb43 b43 0 -0.3
m44 d44 g44 0 b44 finger_up w=1u l=1u nf=2
vd44 d44 0 3
vg44 g44 0 1.5
vb44 b44 0 0.3
m45 d45 g45 0 b45 finger_up w=1u l=1u nf=2
vd45 d45 0 0.5
vg45 g45 0 1.5
vb45 b45 0 -0.6
m46 d46 g46 0 b46 p_up w=10u l=1u
vd46 d46 0 -3
vg46 g46 0 -1.5
vb46 b46 0 0
m47 d47 g47 0 b47 p_up w=10u l=1u
vd47 d47 0 -3
vg47 g47 0 -1.5
vb47 b47 0 0.3
m48 d48 g48 0 b48 p_up w=10u l=1u
vd48 d48 0 -3
vg48 g48 0 -1.5
vb48 b48 0 -0.6
m49 d49 g49 0 b49 p_up w=10u l=1u
vd49 d49 0 -0.5
vg49 g49 0 -1.5
vb49 b49 0 0.6
m50 d50 g50 0 b50 p_up w=10u l=1u
vd50 d50 0 -3
vg50 g50 0 -0.8
vb50 b50 0 -0.3
m51 d51 g51 0 b51 p_base w=10u l=1u
vd51 d51 0 -3
vg51 g51 0 -1.5
vb51 b51 0 0
m52 d52 g52 0 b52 p_base w=10u l=1u
vd52 d52 0 -3
vg52 g52 0 -1.5
vb52 b52 0 0.3
m53 d53 g53 0 b53 p_base w=10u l=1u
vd53 d53 0 -3
vg53 g53 0 -1.5
vb53 b53 0 -0.6
m54 d54 g54 0 b54 p_base w=10u l=1u
vd54 d54 0 -0.5
vg54 g54 0 -1.5
vb54 b54 0 0.6
m55 d55 g55 0 b55 p_base w=10u l=1u
vd55 d55 0 -3
vg55 g55 0 -0.8
vb55 b55 0 -0.3
.op
