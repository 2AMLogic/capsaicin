* Velocity overshoot with a negative geometry-scaled lambda, on both release lines.
* A 1 kohm drain resistor drops most of the 1.5 V supply. At the two
* directly driven biases the field is positive, close to its zero crossing.
.temp 27
.model rev45 nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=1e-9 llambda=-6e-10 rsh=1000
.model rev46 nmos level=54 version=4.6 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=1e-9 llambda=-6e-10 rsh=1000
vg g 0 1.2
vd d 0 1.5
vnear near 0 0.6091675
vedge edge 0 0.60917249
m1 d g 0 0 rev45 w=10u l=0.1u nrd=1 nrs=0
m2 d g 0 0 rev46 w=10u l=0.1u nrd=1 nrs=0
m3 near g 0 0 rev45 w=10u l=0.1u nrd=0 nrs=0
m4 near g 0 0 rev46 w=10u l=0.1u nrd=0 nrs=0
m5 edge g 0 0 rev45 w=10u l=0.1u nrd=0 nrs=0
m6 edge g 0 0 rev46 w=10u l=0.1u nrd=0 nrs=0
* Swap drain and source on the resistive case. The fixed node is now the drain.
m7 0 g d 0 rev45 w=10u l=0.1u nrd=0 nrs=1
m8 0 g d 0 rev46 w=10u l=0.1u nrd=0 nrs=1
* A 0.1 ohm resistor keeps the solved nodes close to the field boundary.
m9 edge g 0 0 rev45 w=10u l=0.1u nrd=0.0001 nrs=0
m10 edge g 0 0 rev46 w=10u l=0.1u nrd=0.0001 nrs=0
.op
* observe: @m1[vdseff] @m1[id] @m1[gm] @m1[gds] @m1[gmbs] @m2[vdseff] @m2[id] @m2[gm] @m2[gds] @m2[gmbs] @m3[id] @m3[gm] @m3[gds] @m3[gmbs] @m4[id] @m4[gm] @m4[gds] @m4[gmbs] @m5[id] @m5[gm] @m5[gds] @m5[gmbs] @m6[id] @m6[gm] @m6[gds] @m6[gmbs] @m7[id] @m7[gm] @m7[gds] @m7[gmbs] @m8[id] @m8[gm] @m8[gds] @m8[gmbs] @m9[id] @m9[gm] @m9[gds] @m9[gmbs] @m10[id] @m10[gm] @m10[gds] @m10[gmbs]
