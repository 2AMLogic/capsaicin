* BSIM4.5.0 conductances on the local branch of the current: (1) a gate
* resistance factor 1/(1 + prwg Vgsteff) near its pole (prwg=-1, Vgsteff near 1),
* where a wide difference step reports the jump in the current as a slope, and
* (2) the drain conductance at zero drain bias with DIBL active, where the
* source/drain swap sits inside the difference stencil.
.model pole nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 rdsw=200 prwg=-1 vsat=8e4
.model dibl nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 pdiblc1=0.39 drout=0.01 dsub=0.56
mpole dpole gpole 0 0 pole w=10u l=1u
mdibl ddibl gdibl 0 0 dibl w=1u l=0.15u
vdp dpole 0 1.5
vgp gpole 0 1.3
vdd ddibl 0 0
vgd gdibl 0 0.3
.op
* reltol: 1e-3
* observe: @mpole[id] @mpole[gm] @mpole[gmbs] @mpole[gds] @mdibl[id] @mdibl[gm] @mdibl[gmbs] @mdibl[gds]
