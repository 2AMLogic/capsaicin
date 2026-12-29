* Intrinsic charges and capacitances at a stride of pinned_gf180mcu_nfet_03v3_grid_cold.sp.
* reltol: 1e-3
* observe: @m.x12.m0[qg] @m.x12.m0[qd] @m.x12.m0[qs] @m.x12.m0[qb] @m.x12.m0[cgg] @m.x12.m0[cgd] @m.x12.m0[cdg] @m.x12.m0[cdd] @m.x12.m0[cbg] @m.x12.m0[cbd] @m.x25.m0[qg] @m.x25.m0[qd] @m.x25.m0[qs] @m.x25.m0[qb] @m.x25.m0[cgg] @m.x25.m0[cgd] @m.x25.m0[cdg] @m.x25.m0[cdd] @m.x25.m0[cbg] @m.x25.m0[cbd] @m.x38.m0[qg] @m.x38.m0[qd] @m.x38.m0[qs] @m.x38.m0[qb] @m.x38.m0[cgg] @m.x38.m0[cgd] @m.x38.m0[cdg] @m.x38.m0[cdd] @m.x38.m0[cbg] @m.x38.m0[cbd] @m.x51.m0[qg] @m.x51.m0[qd] @m.x51.m0[qs] @m.x51.m0[qb] @m.x51.m0[cgg] @m.x51.m0[cgd] @m.x51.m0[cdg] @m.x51.m0[cdd] @m.x51.m0[cbg] @m.x51.m0[cbd] @m.x64.m0[qg] @m.x64.m0[qd] @m.x64.m0[qs] @m.x64.m0[qb] @m.x64.m0[cgg] @m.x64.m0[cgd] @m.x64.m0[cdg] @m.x64.m0[cdd] @m.x64.m0[cbg] @m.x64.m0[cbd] @m.x77.m0[qg] @m.x77.m0[qd] @m.x77.m0[qs] @m.x77.m0[qb] @m.x77.m0[cgg] @m.x77.m0[cgd] @m.x77.m0[cdg] @m.x77.m0[cdd] @m.x77.m0[cbg] @m.x77.m0[cbd] @m.x90.m0[qg] @m.x90.m0[qd] @m.x90.m0[qs] @m.x90.m0[qb] @m.x90.m0[cgg] @m.x90.m0[cgd] @m.x90.m0[cdg] @m.x90.m0[cdd] @m.x90.m0[cbg] @m.x90.m0[cbd] @m.x103.m0[qg] @m.x103.m0[qd] @m.x103.m0[qs] @m.x103.m0[qb] @m.x103.m0[cgg] @m.x103.m0[cgd] @m.x103.m0[cdg] @m.x103.m0[cdd] @m.x103.m0[cbg] @m.x103.m0[cbd] @m.x116.m0[qg] @m.x116.m0[qd] @m.x116.m0[qs] @m.x116.m0[qb] @m.x116.m0[cgg] @m.x116.m0[cgd] @m.x116.m0[cdg] @m.x116.m0[cdd] @m.x116.m0[cbg] @m.x116.m0[cbd] @m.x129.m0[qg] @m.x129.m0[qd] @m.x129.m0[qs] @m.x129.m0[qb] @m.x129.m0[cgg] @m.x129.m0[cgd] @m.x129.m0[cdg] @m.x129.m0[cdd] @m.x129.m0[cbg] @m.x129.m0[cbd] @m.x142.m0[qg] @m.x142.m0[qd] @m.x142.m0[qs] @m.x142.m0[qb] @m.x142.m0[cgg] @m.x142.m0[cgd] @m.x142.m0[cdg] @m.x142.m0[cdd] @m.x142.m0[cbg] @m.x142.m0[cbd] @m.x155.m0[qg] @m.x155.m0[qd] @m.x155.m0[qs] @m.x155.m0[qb] @m.x155.m0[cgg] @m.x155.m0[cgd] @m.x155.m0[cdg] @m.x155.m0[cdd] @m.x155.m0[cbg] @m.x155.m0[cbd] @m.x168.m0[qg] @m.x168.m0[qd] @m.x168.m0[qs] @m.x168.m0[qb] @m.x168.m0[cgg] @m.x168.m0[cgd] @m.x168.m0[cdg] @m.x168.m0[cdd] @m.x168.m0[cbg] @m.x168.m0[cbd] @m.x181.m0[qg] @m.x181.m0[qd] @m.x181.m0[qs] @m.x181.m0[qb] @m.x181.m0[cgg] @m.x181.m0[cgd] @m.x181.m0[cdg] @m.x181.m0[cdd] @m.x181.m0[cbg] @m.x181.m0[cbd] @m.x194.m0[qg] @m.x194.m0[qd] @m.x194.m0[qs] @m.x194.m0[qb] @m.x194.m0[cgg] @m.x194.m0[cgd] @m.x194.m0[cdg] @m.x194.m0[cdd] @m.x194.m0[cbg] @m.x194.m0[cbd]
.include "$CAPSAICIN_PDK_GF180MCU/design.spice"
.lib "$CAPSAICIN_PDK_GF180MCU/sm141064.spice" typical
.temp -40
x12 d12 g12 0 b12 nfet_03v3 w=1u l=0.28u
vd12 d12 0 0
vg12 g12 0 3.025
vb12 b12 0 0
x25 d25 g25 0 b25 nfet_03v3 w=1u l=0.28u
vd25 d25 0 0.825
vg25 g25 0 3.025
vb25 b25 0 0
x38 d38 g38 0 b38 nfet_03v3 w=1u l=0.28u
vd38 d38 0 1.65
vg38 g38 0 3.025
vb38 b38 0 0
x51 d51 g51 0 b51 nfet_03v3 w=1u l=0.28u
vd51 d51 0 2.475
vg51 g51 0 3.025
vb51 b51 0 0
x64 d64 g64 0 b64 nfet_03v3 w=1u l=0.28u
vd64 d64 0 3.3
vg64 g64 0 3.025
vb64 b64 0 0
x77 d77 g77 0 b77 nfet_03v3 w=1u l=0.28u
vd77 d77 0 0
vg77 g77 0 3.025
vb77 b77 0 -1.65
x90 d90 g90 0 b90 nfet_03v3 w=1u l=0.28u
vd90 d90 0 0.825
vg90 g90 0 3.025
vb90 b90 0 -1.65
x103 d103 g103 0 b103 nfet_03v3 w=1u l=0.28u
vd103 d103 0 1.65
vg103 g103 0 3.025
vb103 b103 0 -1.65
x116 d116 g116 0 b116 nfet_03v3 w=1u l=0.28u
vd116 d116 0 2.475
vg116 g116 0 3.025
vb116 b116 0 -1.65
x129 d129 g129 0 b129 nfet_03v3 w=1u l=0.28u
vd129 d129 0 3.3
vg129 g129 0 3.025
vb129 b129 0 -1.65
x142 d142 g142 0 b142 nfet_03v3 w=1u l=0.28u
vd142 d142 0 0
vg142 g142 0 3.025
vb142 b142 0 -3.3
x155 d155 g155 0 b155 nfet_03v3 w=1u l=0.28u
vd155 d155 0 0.825
vg155 g155 0 3.025
vb155 b155 0 -3.3
x168 d168 g168 0 b168 nfet_03v3 w=1u l=0.28u
vd168 d168 0 1.65
vg168 g168 0 3.025
vb168 b168 0 -3.3
x181 d181 g181 0 b181 nfet_03v3 w=1u l=0.28u
vd181 d181 0 2.475
vg181 g181 0 3.025
vb181 b181 0 -3.3
x194 d194 g194 0 b194 nfet_03v3 w=1u l=0.28u
vd194 d194 0 3.3
vg194 g194 0 3.025
vb194 b194 0 -3.3
