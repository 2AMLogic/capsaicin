* The geometry scaling the oracle applies to a card (docs/bsim4.md, the geometry probe): a card's
* `l<p>`, `w<p>` and `p<p>` enter `Vth`, `Vgsteff`, `Vdsat` and the current through
* `p + lp/Leff + wp/Weff' + pp/(Leff Weff')`, with the effective length and the effective width of one
* finger of (1.3.5) and (1.3.6) in micrometres. No manual lists these names; the BSIM4.5.0 manual's
* equations hold with the scaled parameter in place of `p`. The `gl`, `gw` and `gp` cards carry the
* length, width and product terms of one set of parameters on the intrinsic card; the width and product
* values are ten times the length values, so that at 10 um x 1 um all three act with the same weight.
* The cards are held at four geometries, so the 1/Leff and 1/Weff' dependences separate, in the linear
* region, in saturation with reverse body bias, and in subthreshold.
.model base nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=1e5 dsub=0.56 drout=0.56 pscbe1=1e8 pscbe2=0 paramchk=0
.model gl nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=1e5 dsub=0.56 drout=0.56 pscbe1=1e8 pscbe2=0 paramchk=0 lvth0=0.01 lk1=0.02 lk2=0.001 lk3=0.5 lk3b=0.05 lw0=1e-7 lnfactor=0.2 llpe0=5e-8 llpeb=2e-9 ldvt0=0.5 ldvt1=0.1 ldvt2=0.02 ldsub=0.1 ldrout=0.1 leta0=0.02 letab=0.02 lminv=0.05 lvoff=0.01 lcit=1e-4 lcdsc=2e-4 lketa=0.04 la0=0.2 lags=0.01 lb0=1e-7 lb1=1e-7 lu0=4e-3 lua=1e-10 lub=1e-19 luc=1e-11 lup=0.05 llp=2e-7 lrdsw=20 lprwg=0.1 lwr=0.1 lvsat=4e4 ldelta=0.01 lpclm=0.3 lpdiblc2=1e-3 lpdiblcb=0.1 lpvag=0.1 lalpha0=1e-8 lbeta0=1 lalpha1=0.5 ldwg=1e-9 ldwb=1e-9 lndep=3e16 lnsd=1e19 lngate=3e18 lxj=5e-8 lphin=0.01 lvfb=0.1
.model gw nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=1e5 dsub=0.56 drout=0.56 pscbe1=1e8 pscbe2=0 paramchk=0 wvth0=0.1 wk1=0.2 wk2=0.01 wk3=5 wk3b=0.5 ww0=1e-06 wnfactor=2 wlpe0=5e-07 wlpeb=2e-08 wdvt0=5 wdvt1=1 wdvt2=0.2 wdsub=1 wdrout=1 weta0=0.2 wetab=0.2 wminv=0.5 wvoff=0.1 wcit=0.001 wcdsc=0.002 wketa=0.4 wa0=2 wags=0.1 wb0=1e-06 wb1=1e-06 wu0=0.04 wua=1e-09 wub=1e-18 wuc=1e-10 wup=0.5 wlp=2e-06 wrdsw=200 wprwg=1 wwr=1 wvsat=400000 wdelta=0.1 wpclm=3 wpdiblc2=0.01 wpdiblcb=1 wpvag=1 walpha0=1e-07 wbeta0=10 walpha1=5 wdwg=1e-08 wdwb=1e-08 wndep=3e+17 wnsd=1e+20 wngate=3e+19 wxj=5e-07 wphin=0.1 wvfb=1
.model gp nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=1e5 dsub=0.56 drout=0.56 pscbe1=1e8 pscbe2=0 paramchk=0 pvth0=0.1 pk1=0.2 pk2=0.01 pk3=5 pk3b=0.5 pw0=1e-06 pnfactor=2 plpe0=5e-07 plpeb=2e-08 pdvt0=5 pdvt1=1 pdvt2=0.2 pdsub=1 pdrout=1 peta0=0.2 petab=0.2 pminv=0.5 pvoff=0.1 pcit=0.001 pcdsc=0.002 pketa=0.4 pa0=2 pags=0.1 pb0=1e-06 pb1=1e-06 pu0=0.04 pua=1e-09 pub=1e-18 puc=1e-10 pup=0.5 plp=2e-06 prdsw=200 pprwg=1 pwr=1 pvsat=400000 pdelta=0.1 ppclm=3 ppdiblc2=0.01 ppdiblcb=1 ppvag=1 palpha0=1e-07 pbeta0=10 palpha1=5 pdwg=1e-08 pdwb=1e-08 pndep=3e+17 pnsd=1e+20 pngate=3e+19 pxj=5e-07 pphin=0.1 pvfb=1
.model gall nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=1e5 dsub=0.56 drout=0.56 pscbe1=1e8 pscbe2=0 paramchk=0 lvth0=0.01 lk1=0.02 lk2=0.001 lk3=0.5 lk3b=0.05 lw0=1e-7 lnfactor=0.2 llpe0=5e-8 llpeb=2e-9 ldvt0=0.5 ldvt1=0.1 ldvt2=0.02 ldsub=0.1 ldrout=0.1 leta0=0.02 letab=0.02 lminv=0.05 lvoff=0.01 lcit=1e-4 lcdsc=2e-4 lketa=0.04 la0=0.2 lags=0.01 lb0=1e-7 lb1=1e-7 lu0=4e-3 lua=1e-10 lub=1e-19 luc=1e-11 lup=0.05 llp=2e-7 lrdsw=20 lprwg=0.1 lwr=0.1 lvsat=4e4 ldelta=0.01 lpclm=0.3 lpdiblc2=1e-3 lpdiblcb=0.1 lpvag=0.1 lalpha0=1e-8 lbeta0=1 lalpha1=0.5 ldwg=1e-9 ldwb=1e-9 lndep=3e16 lnsd=1e19 lngate=3e18 lxj=5e-8 lphin=0.01 lvfb=0.1 wvth0=0.1 wk1=0.2 wk2=0.01 wk3=5 wk3b=0.5 ww0=1e-06 wnfactor=2 wlpe0=5e-07 wlpeb=2e-08 wdvt0=5 wdvt1=1 wdvt2=0.2 wdsub=1 wdrout=1 weta0=0.2 wetab=0.2 wminv=0.5 wvoff=0.1 wcit=0.001 wcdsc=0.002 wketa=0.4 wa0=2 wags=0.1 wb0=1e-06 wb1=1e-06 wu0=0.04 wua=1e-09 wub=1e-18 wuc=1e-10 wup=0.5 wlp=2e-06 wrdsw=200 wprwg=1 wwr=1 wvsat=400000 wdelta=0.1 wpclm=3 wpdiblc2=0.01 wpdiblcb=1 wpvag=1 walpha0=1e-07 wbeta0=10 walpha1=5 wdwg=1e-08 wdwb=1e-08 wndep=3e+17 wnsd=1e+20 wngate=3e+19 wxj=5e-07 wphin=0.1 wvfb=1 pvth0=0.1 pk1=0.2 pk2=0.01 pk3=5 pk3b=0.5 pw0=1e-06 pnfactor=2 plpe0=5e-07 plpeb=2e-08 pdvt0=5 pdvt1=1 pdvt2=0.2 pdsub=1 pdrout=1 peta0=0.2 petab=0.2 pminv=0.5 pvoff=0.1 pcit=0.001 pcdsc=0.002 pketa=0.4 pa0=2 pags=0.1 pb0=1e-06 pb1=1e-06 pu0=0.04 pua=1e-09 pub=1e-18 puc=1e-10 pup=0.5 plp=2e-06 prdsw=200 pprwg=1 pwr=1 pvsat=400000 pdelta=0.1 ppclm=3 ppdiblc2=0.01 ppdiblcb=1 ppvag=1 palpha0=1e-07 pbeta0=10 palpha1=5 pdwg=1e-08 pdwb=1e-08 pndep=3e+17 pnsd=1e+20 pngate=3e+19 pxj=5e-07 pphin=0.1 pvfb=1
m1 d1 g1 0 b1 base w=10u l=1u
vd1 d1 0 0.1
vg1 g1 0 1.5
vb1 b1 0 0.0
m2 d2 g2 0 b2 base w=10u l=1u
vd2 d2 0 2.0
vg2 g2 0 1.5
vb2 b2 0 -1.5
m3 d3 g3 0 b3 base w=10u l=1u
vd3 d3 0 0.1
vg3 g3 0 0.1
vb3 b3 0 0.0
m4 d4 g4 0 b4 gl w=10u l=1u
vd4 d4 0 0.1
vg4 g4 0 1.5
vb4 b4 0 0.0
m5 d5 g5 0 b5 gl w=10u l=1u
vd5 d5 0 2.0
vg5 g5 0 1.5
vb5 b5 0 -1.5
m6 d6 g6 0 b6 gl w=10u l=1u
vd6 d6 0 0.1
vg6 g6 0 0.1
vb6 b6 0 0.0
m7 d7 g7 0 b7 gl w=10u l=0.3u
vd7 d7 0 0.1
vg7 g7 0 1.5
vb7 b7 0 0.0
m8 d8 g8 0 b8 gl w=10u l=0.3u
vd8 d8 0 2.0
vg8 g8 0 1.5
vb8 b8 0 -1.5
m9 d9 g9 0 b9 gl w=10u l=0.3u
vd9 d9 0 0.1
vg9 g9 0 0.1
vb9 b9 0 0.0
m10 d10 g10 0 b10 gl w=1u l=1u
vd10 d10 0 0.1
vg10 g10 0 1.5
vb10 b10 0 0.0
m11 d11 g11 0 b11 gl w=1u l=1u
vd11 d11 0 2.0
vg11 g11 0 1.5
vb11 b11 0 -1.5
m12 d12 g12 0 b12 gl w=1u l=1u
vd12 d12 0 0.1
vg12 g12 0 0.1
vb12 b12 0 0.0
m13 d13 g13 0 b13 gl w=100u l=3u
vd13 d13 0 0.1
vg13 g13 0 1.5
vb13 b13 0 0.0
m14 d14 g14 0 b14 gl w=100u l=3u
vd14 d14 0 2.0
vg14 g14 0 1.5
vb14 b14 0 -1.5
m15 d15 g15 0 b15 gl w=100u l=3u
vd15 d15 0 0.1
vg15 g15 0 0.1
vb15 b15 0 0.0
m16 d16 g16 0 b16 gw w=10u l=1u
vd16 d16 0 0.1
vg16 g16 0 1.5
vb16 b16 0 0.0
m17 d17 g17 0 b17 gw w=10u l=1u
vd17 d17 0 2.0
vg17 g17 0 1.5
vb17 b17 0 -1.5
m18 d18 g18 0 b18 gw w=10u l=1u
vd18 d18 0 0.1
vg18 g18 0 0.1
vb18 b18 0 0.0
m19 d19 g19 0 b19 gw w=10u l=0.3u
vd19 d19 0 0.1
vg19 g19 0 1.5
vb19 b19 0 0.0
m20 d20 g20 0 b20 gw w=10u l=0.3u
vd20 d20 0 2.0
vg20 g20 0 1.5
vb20 b20 0 -1.5
m21 d21 g21 0 b21 gw w=10u l=0.3u
vd21 d21 0 0.1
vg21 g21 0 0.1
vb21 b21 0 0.0
m22 d22 g22 0 b22 gw w=1u l=1u
vd22 d22 0 0.1
vg22 g22 0 1.5
vb22 b22 0 0.0
m23 d23 g23 0 b23 gw w=1u l=1u
vd23 d23 0 2.0
vg23 g23 0 1.5
vb23 b23 0 -1.5
m24 d24 g24 0 b24 gw w=1u l=1u
vd24 d24 0 0.1
vg24 g24 0 0.1
vb24 b24 0 0.0
m25 d25 g25 0 b25 gw w=100u l=3u
vd25 d25 0 0.1
vg25 g25 0 1.5
vb25 b25 0 0.0
m26 d26 g26 0 b26 gw w=100u l=3u
vd26 d26 0 2.0
vg26 g26 0 1.5
vb26 b26 0 -1.5
m27 d27 g27 0 b27 gw w=100u l=3u
vd27 d27 0 0.1
vg27 g27 0 0.1
vb27 b27 0 0.0
m28 d28 g28 0 b28 gp w=10u l=1u
vd28 d28 0 0.1
vg28 g28 0 1.5
vb28 b28 0 0.0
m29 d29 g29 0 b29 gp w=10u l=1u
vd29 d29 0 2.0
vg29 g29 0 1.5
vb29 b29 0 -1.5
m30 d30 g30 0 b30 gp w=10u l=1u
vd30 d30 0 0.1
vg30 g30 0 0.1
vb30 b30 0 0.0
m31 d31 g31 0 b31 gp w=10u l=0.3u
vd31 d31 0 0.1
vg31 g31 0 1.5
vb31 b31 0 0.0
m32 d32 g32 0 b32 gp w=10u l=0.3u
vd32 d32 0 2.0
vg32 g32 0 1.5
vb32 b32 0 -1.5
m33 d33 g33 0 b33 gp w=10u l=0.3u
vd33 d33 0 0.1
vg33 g33 0 0.1
vb33 b33 0 0.0
m34 d34 g34 0 b34 gp w=1u l=1u
vd34 d34 0 0.1
vg34 g34 0 1.5
vb34 b34 0 0.0
m35 d35 g35 0 b35 gp w=1u l=1u
vd35 d35 0 2.0
vg35 g35 0 1.5
vb35 b35 0 -1.5
m36 d36 g36 0 b36 gp w=1u l=1u
vd36 d36 0 0.1
vg36 g36 0 0.1
vb36 b36 0 0.0
m37 d37 g37 0 b37 gp w=100u l=3u
vd37 d37 0 0.1
vg37 g37 0 1.5
vb37 b37 0 0.0
m38 d38 g38 0 b38 gp w=100u l=3u
vd38 d38 0 2.0
vg38 g38 0 1.5
vb38 b38 0 -1.5
m39 d39 g39 0 b39 gp w=100u l=3u
vd39 d39 0 0.1
vg39 g39 0 0.1
vb39 b39 0 0.0
m40 d40 g40 0 b40 gall w=10u l=1u
vd40 d40 0 0.1
vg40 g40 0 1.5
vb40 b40 0 0.0
m41 d41 g41 0 b41 gall w=10u l=1u
vd41 d41 0 2.0
vg41 g41 0 1.5
vb41 b41 0 -1.5
m42 d42 g42 0 b42 gall w=10u l=1u
vd42 d42 0 0.1
vg42 g42 0 0.1
vb42 b42 0 0.0
m43 d43 g43 0 b43 gall w=10u l=0.3u
vd43 d43 0 0.1
vg43 g43 0 1.5
vb43 b43 0 0.0
m44 d44 g44 0 b44 gall w=10u l=0.3u
vd44 d44 0 2.0
vg44 g44 0 1.5
vb44 b44 0 -1.5
m45 d45 g45 0 b45 gall w=10u l=0.3u
vd45 d45 0 0.1
vg45 g45 0 0.1
vb45 b45 0 0.0
m46 d46 g46 0 b46 gall w=1u l=1u
vd46 d46 0 0.1
vg46 g46 0 1.5
vb46 b46 0 0.0
m47 d47 g47 0 b47 gall w=1u l=1u
vd47 d47 0 2.0
vg47 g47 0 1.5
vb47 b47 0 -1.5
m48 d48 g48 0 b48 gall w=1u l=1u
vd48 d48 0 0.1
vg48 g48 0 0.1
vb48 b48 0 0.0
m49 d49 g49 0 b49 gall w=100u l=3u
vd49 d49 0 0.1
vg49 g49 0 1.5
vb49 b49 0 0.0
m50 d50 g50 0 b50 gall w=100u l=3u
vd50 d50 0 2.0
vg50 g50 0 1.5
vb50 b50 0 -1.5
m51 d51 g51 0 b51 gall w=100u l=3u
vd51 d51 0 0.1
vg51 g51 0 0.1
vb51 b51 0 0.0
.op
* observe: @m1[vth] @m1[vgsteff] @m1[vdsat] @m1[vdseff] @m1[id] @m1[gm] @m1[gds] @m1[gmbs] @m1[isub] @m2[vth] @m2[vgsteff] @m2[vdsat] @m2[vdseff] @m2[id] @m2[gm] @m2[gds] @m2[gmbs] @m2[isub] @m3[vth] @m3[vgsteff] @m3[vdsat] @m3[vdseff] @m3[id] @m3[gm] @m3[gds] @m3[gmbs] @m3[isub] @m4[vth] @m4[vgsteff] @m4[vdsat] @m4[vdseff] @m4[id] @m4[gm] @m4[gds] @m4[gmbs] @m4[isub] @m5[vth] @m5[vgsteff] @m5[vdsat] @m5[vdseff] @m5[id] @m5[gm] @m5[gds] @m5[gmbs] @m5[isub] @m6[vth] @m6[vgsteff] @m6[vdsat] @m6[vdseff] @m6[id] @m6[gm] @m6[gds] @m6[gmbs] @m6[isub] @m7[vth] @m7[vgsteff] @m7[vdsat] @m7[vdseff] @m7[id] @m7[gm] @m7[gds] @m7[gmbs] @m7[isub] @m8[vth] @m8[vgsteff] @m8[vdsat] @m8[vdseff] @m8[id] @m8[gm] @m8[gds] @m8[gmbs] @m8[isub] @m9[vth] @m9[vgsteff] @m9[vdsat] @m9[vdseff] @m9[id] @m9[gm] @m9[gds] @m9[gmbs] @m9[isub] @m10[vth] @m10[vgsteff] @m10[vdsat] @m10[vdseff] @m10[id] @m10[gm] @m10[gds] @m10[gmbs] @m10[isub] @m11[vth] @m11[vgsteff] @m11[vdsat] @m11[vdseff] @m11[id] @m11[gm] @m11[gds] @m11[gmbs] @m11[isub] @m12[vth] @m12[vgsteff] @m12[vdsat] @m12[vdseff] @m12[id] @m12[gm] @m12[gds] @m12[gmbs] @m12[isub] @m13[vth] @m13[vgsteff] @m13[vdsat] @m13[vdseff] @m13[id] @m13[gm] @m13[gds] @m13[gmbs] @m13[isub] @m14[vth] @m14[vgsteff] @m14[vdsat] @m14[vdseff] @m14[id] @m14[gm] @m14[gds] @m14[gmbs] @m14[isub] @m15[vth] @m15[vgsteff] @m15[vdsat] @m15[vdseff] @m15[id] @m15[gm] @m15[gds] @m15[gmbs] @m15[isub] @m16[vth] @m16[vgsteff] @m16[vdsat] @m16[vdseff] @m16[id] @m16[gm] @m16[gds] @m16[gmbs] @m16[isub] @m17[vth] @m17[vgsteff] @m17[vdsat] @m17[vdseff] @m17[id] @m17[gm] @m17[gds] @m17[gmbs] @m17[isub] @m18[vth] @m18[vgsteff] @m18[vdsat] @m18[vdseff] @m18[id] @m18[gm] @m18[gds] @m18[gmbs] @m18[isub] @m19[vth] @m19[vgsteff] @m19[vdsat] @m19[vdseff] @m19[id] @m19[gm] @m19[gds] @m19[gmbs] @m19[isub] @m20[vth] @m20[vgsteff] @m20[vdsat] @m20[vdseff] @m20[id] @m20[gm] @m20[gds] @m20[gmbs] @m20[isub] @m21[vth] @m21[vgsteff] @m21[vdsat] @m21[vdseff] @m21[id] @m21[gm] @m21[gds] @m21[gmbs] @m21[isub] @m22[vth] @m22[vgsteff] @m22[vdsat] @m22[vdseff] @m22[id] @m22[gm] @m22[gds] @m22[gmbs] @m22[isub] @m23[vth] @m23[vgsteff] @m23[vdsat] @m23[vdseff] @m23[id] @m23[gm] @m23[gds] @m23[gmbs] @m23[isub] @m24[vth] @m24[vgsteff] @m24[vdsat] @m24[vdseff] @m24[id] @m24[gm] @m24[gds] @m24[gmbs] @m24[isub] @m25[vth] @m25[vgsteff] @m25[vdsat] @m25[vdseff] @m25[id] @m25[gm] @m25[gds] @m25[gmbs] @m25[isub] @m26[vth] @m26[vgsteff] @m26[vdsat] @m26[vdseff] @m26[id] @m26[gm] @m26[gds] @m26[gmbs] @m26[isub] @m27[vth] @m27[vgsteff] @m27[vdsat] @m27[vdseff] @m27[id] @m27[gm] @m27[gds] @m27[gmbs] @m27[isub] @m28[vth] @m28[vgsteff] @m28[vdsat] @m28[vdseff] @m28[id] @m28[gm] @m28[gds] @m28[gmbs] @m28[isub] @m29[vth] @m29[vgsteff] @m29[vdsat] @m29[vdseff] @m29[id] @m29[gm] @m29[gds] @m29[gmbs] @m29[isub] @m30[vth] @m30[vgsteff] @m30[vdsat] @m30[vdseff] @m30[id] @m30[gm] @m30[gds] @m30[gmbs] @m30[isub] @m31[vth] @m31[vgsteff] @m31[vdsat] @m31[vdseff] @m31[id] @m31[gm] @m31[gds] @m31[gmbs] @m31[isub] @m32[vth] @m32[vgsteff] @m32[vdsat] @m32[vdseff] @m32[id] @m32[gm] @m32[gds] @m32[gmbs] @m32[isub] @m33[vth] @m33[vgsteff] @m33[vdsat] @m33[vdseff] @m33[id] @m33[gm] @m33[gds] @m33[gmbs] @m33[isub] @m34[vth] @m34[vgsteff] @m34[vdsat] @m34[vdseff] @m34[id] @m34[gm] @m34[gds] @m34[gmbs] @m34[isub] @m35[vth] @m35[vgsteff] @m35[vdsat] @m35[vdseff] @m35[id] @m35[gm] @m35[gds] @m35[gmbs] @m35[isub] @m36[vth] @m36[vgsteff] @m36[vdsat] @m36[vdseff] @m36[id] @m36[gm] @m36[gds] @m36[gmbs] @m36[isub] @m37[vth] @m37[vgsteff] @m37[vdsat] @m37[vdseff] @m37[id] @m37[gm] @m37[gds] @m37[gmbs] @m37[isub] @m38[vth] @m38[vgsteff] @m38[vdsat] @m38[vdseff] @m38[id] @m38[gm] @m38[gds] @m38[gmbs] @m38[isub] @m39[vth] @m39[vgsteff] @m39[vdsat] @m39[vdseff] @m39[id] @m39[gm] @m39[gds] @m39[gmbs] @m39[isub] @m40[vth] @m40[vgsteff] @m40[vdsat] @m40[vdseff] @m40[id] @m40[gm] @m40[gds] @m40[gmbs] @m40[isub] @m41[vth] @m41[vgsteff] @m41[vdsat] @m41[vdseff] @m41[id] @m41[gm] @m41[gds] @m41[gmbs] @m41[isub] @m42[vth] @m42[vgsteff] @m42[vdsat] @m42[vdseff] @m42[id] @m42[gm] @m42[gds] @m42[gmbs] @m42[isub] @m43[vth] @m43[vgsteff] @m43[vdsat] @m43[vdseff] @m43[id] @m43[gm] @m43[gds] @m43[gmbs] @m43[isub] @m44[vth] @m44[vgsteff] @m44[vdsat] @m44[vdseff] @m44[id] @m44[gm] @m44[gds] @m44[gmbs] @m44[isub] @m45[vth] @m45[vgsteff] @m45[vdsat] @m45[vdseff] @m45[id] @m45[gm] @m45[gds] @m45[gmbs] @m45[isub] @m46[vth] @m46[vgsteff] @m46[vdsat] @m46[vdseff] @m46[id] @m46[gm] @m46[gds] @m46[gmbs] @m46[isub] @m47[vth] @m47[vgsteff] @m47[vdsat] @m47[vdseff] @m47[id] @m47[gm] @m47[gds] @m47[gmbs] @m47[isub] @m48[vth] @m48[vgsteff] @m48[vdsat] @m48[vdseff] @m48[id] @m48[gm] @m48[gds] @m48[gmbs] @m48[isub] @m49[vth] @m49[vgsteff] @m49[vdsat] @m49[vdseff] @m49[id] @m49[gm] @m49[gds] @m49[gmbs] @m49[isub] @m50[vth] @m50[vgsteff] @m50[vdsat] @m50[vdseff] @m50[id] @m50[gm] @m50[gds] @m50[gmbs] @m50[isub] @m51[vth] @m51[vgsteff] @m51[vdsat] @m51[vdseff] @m51[id] @m51[gm] @m51[gds] @m51[gmbs] @m51[isub]
* reltol: 2e-4
.end
