* Charges of the conducting sky130 wrappers at three body biases.
* reltol: 1e-3
.lib "$CAPSAICIN_PDK_SKY130/models/sky130.lib.spice" tt
.temp 27
x1l d1l g1l s1l b1l sky130_fd_pr__nfet_01v8 w=3 l=0.18 nf=2
vd1l d1l 0 0.05
vg1l g1l 0 1.2
vs1l s1l 0 0
vb1l b1l 0 -0.0011
x1m d1m g1m s1m b1m sky130_fd_pr__nfet_01v8 w=3 l=0.18 nf=2
vd1m d1m 0 0.05
vg1m g1m 0 1.2
vs1m s1m 0 0
vb1m b1m 0 -0.001
x1h d1h g1h s1h b1h sky130_fd_pr__nfet_01v8 w=3 l=0.18 nf=2
vd1h d1h 0 0.05
vg1h g1h 0 1.2
vs1h s1h 0 0
vb1h b1h 0 -0.0009
x2l d2l g2l s2l b2l sky130_fd_pr__nfet_01v8 w=3 l=0.18 nf=2
vd2l d2l 0 0.6
vg2l g2l 0 0.9
vs2l s2l 0 0
vb2l b2l 0 -0.5001
x2m d2m g2m s2m b2m sky130_fd_pr__nfet_01v8 w=3 l=0.18 nf=2
vd2m d2m 0 0.6
vg2m g2m 0 0.9
vs2m s2m 0 0
vb2m b2m 0 -0.5
x2h d2h g2h s2h b2h sky130_fd_pr__nfet_01v8 w=3 l=0.18 nf=2
vd2h d2h 0 0.6
vg2h g2h 0 0.9
vs2h s2h 0 0
vb2h b2h 0 -0.4999
x3l d3l g3l s3l b3l sky130_fd_pr__nfet_01v8 w=3 l=0.18 nf=2
vd3l d3l 0 1.8
vg3l g3l 0 1.2
vs3l s3l 0 0
vb3l b3l 0 -0.0011
x3m d3m g3m s3m b3m sky130_fd_pr__nfet_01v8 w=3 l=0.18 nf=2
vd3m d3m 0 1.8
vg3m g3m 0 1.2
vs3m s3m 0 0
vb3m b3m 0 -0.001
x3h d3h g3h s3h b3h sky130_fd_pr__nfet_01v8 w=3 l=0.18 nf=2
vd3h d3h 0 1.8
vg3h g3h 0 1.2
vs3h s3h 0 0
vb3h b3h 0 -0.0009
x4l d4l g4l s4l b4l sky130_fd_pr__nfet_01v8 w=3 l=0.18 nf=2
vd4l d4l 0 1.8
vg4l g4l 0 1.8
vs4l s4l 0 0
vb4l b4l 0 -0.9001
x4m d4m g4m s4m b4m sky130_fd_pr__nfet_01v8 w=3 l=0.18 nf=2
vd4m d4m 0 1.8
vg4m g4m 0 1.8
vs4m s4m 0 0
vb4m b4m 0 -0.9
x4h d4h g4h s4h b4h sky130_fd_pr__nfet_01v8 w=3 l=0.18 nf=2
vd4h d4h 0 1.8
vg4h g4h 0 1.8
vs4h s4h 0 0
vb4h b4h 0 -0.8999
x5l d5l g5l s5l b5l sky130_fd_pr__nfet_01v8 w=3 l=0.18 nf=2
vd5l d5l 0 1.2
vg5l g5l 0 0.5
vs5l s5l 0 0
vb5l b5l 0 -0.0011
x5m d5m g5m s5m b5m sky130_fd_pr__nfet_01v8 w=3 l=0.18 nf=2
vd5m d5m 0 1.2
vg5m g5m 0 0.5
vs5m s5m 0 0
vb5m b5m 0 -0.001
x5h d5h g5h s5h b5h sky130_fd_pr__nfet_01v8 w=3 l=0.18 nf=2
vd5h d5h 0 1.2
vg5h g5h 0 0.5
vs5h s5h 0 0
vb5h b5h 0 -0.0009
x6l d6l g6l s6l b6l sky130_fd_pr__nfet_01v8 w=3 l=0.18 nf=2
vd6l d6l 0 -0.6
vg6l g6l 0 1.2
vs6l s6l 0 0
vb6l b6l 0 -1.0001
x6m d6m g6m s6m b6m sky130_fd_pr__nfet_01v8 w=3 l=0.18 nf=2
vd6m d6m 0 -0.6
vg6m g6m 0 1.2
vs6m s6m 0 0
vb6m b6m 0 -1
x6h d6h g6h s6h b6h sky130_fd_pr__nfet_01v8 w=3 l=0.18 nf=2
vd6h d6h 0 -0.6
vg6h g6h 0 1.2
vs6h s6h 0 0
vb6h b6h 0 -0.9999
x7l d7l g7l s7l b7l sky130_fd_pr__nfet_01v8 w=3 l=0.18 nf=2
vd7l d7l 0 -1.2
vg7l g7l 0 1.8
vs7l s7l 0 0
vb7l b7l 0 -1.5001
x7m d7m g7m s7m b7m sky130_fd_pr__nfet_01v8 w=3 l=0.18 nf=2
vd7m d7m 0 -1.2
vg7m g7m 0 1.8
vs7m s7m 0 0
vb7m b7m 0 -1.5
x7h d7h g7h s7h b7h sky130_fd_pr__nfet_01v8 w=3 l=0.18 nf=2
vd7h d7h 0 -1.2
vg7h g7h 0 1.8
vs7h s7h 0 0
vb7h b7h 0 -1.4999
x8l d8l g8l s8l b8l sky130_fd_pr__pfet_01v8 w=6 l=0.5 nf=3
vd8l d8l 0 -0.05
vg8l g8l 0 -1.2
vs8l s8l 0 0
vb8l b8l 0 0.0011
x8m d8m g8m s8m b8m sky130_fd_pr__pfet_01v8 w=6 l=0.5 nf=3
vd8m d8m 0 -0.05
vg8m g8m 0 -1.2
vs8m s8m 0 0
vb8m b8m 0 0.001
x8h d8h g8h s8h b8h sky130_fd_pr__pfet_01v8 w=6 l=0.5 nf=3
vd8h d8h 0 -0.05
vg8h g8h 0 -1.2
vs8h s8h 0 0
vb8h b8h 0 0.0009
x9l d9l g9l s9l b9l sky130_fd_pr__pfet_01v8 w=6 l=0.5 nf=3
vd9l d9l 0 -0.6
vg9l g9l 0 -0.9
vs9l s9l 0 0
vb9l b9l 0 0.5001
x9m d9m g9m s9m b9m sky130_fd_pr__pfet_01v8 w=6 l=0.5 nf=3
vd9m d9m 0 -0.6
vg9m g9m 0 -0.9
vs9m s9m 0 0
vb9m b9m 0 0.5
x9h d9h g9h s9h b9h sky130_fd_pr__pfet_01v8 w=6 l=0.5 nf=3
vd9h d9h 0 -0.6
vg9h g9h 0 -0.9
vs9h s9h 0 0
vb9h b9h 0 0.4999
x10l d10l g10l s10l b10l sky130_fd_pr__pfet_01v8 w=6 l=0.5 nf=3
vd10l d10l 0 -1.8
vg10l g10l 0 -1.2
vs10l s10l 0 0
vb10l b10l 0 0.0011
x10m d10m g10m s10m b10m sky130_fd_pr__pfet_01v8 w=6 l=0.5 nf=3
vd10m d10m 0 -1.8
vg10m g10m 0 -1.2
vs10m s10m 0 0
vb10m b10m 0 0.001
x10h d10h g10h s10h b10h sky130_fd_pr__pfet_01v8 w=6 l=0.5 nf=3
vd10h d10h 0 -1.8
vg10h g10h 0 -1.2
vs10h s10h 0 0
vb10h b10h 0 0.0009
x11l d11l g11l s11l b11l sky130_fd_pr__pfet_01v8 w=6 l=0.5 nf=3
vd11l d11l 0 -1.8
vg11l g11l 0 -1.8
vs11l s11l 0 0
vb11l b11l 0 0.9001
x11m d11m g11m s11m b11m sky130_fd_pr__pfet_01v8 w=6 l=0.5 nf=3
vd11m d11m 0 -1.8
vg11m g11m 0 -1.8
vs11m s11m 0 0
vb11m b11m 0 0.9
x11h d11h g11h s11h b11h sky130_fd_pr__pfet_01v8 w=6 l=0.5 nf=3
vd11h d11h 0 -1.8
vg11h g11h 0 -1.8
vs11h s11h 0 0
vb11h b11h 0 0.8999
x12l d12l g12l s12l b12l sky130_fd_pr__pfet_01v8 w=6 l=0.5 nf=3
vd12l d12l 0 -1.2
vg12l g12l 0 -0.5
vs12l s12l 0 0
vb12l b12l 0 0.0011
x12m d12m g12m s12m b12m sky130_fd_pr__pfet_01v8 w=6 l=0.5 nf=3
vd12m d12m 0 -1.2
vg12m g12m 0 -0.5
vs12m s12m 0 0
vb12m b12m 0 0.001
x12h d12h g12h s12h b12h sky130_fd_pr__pfet_01v8 w=6 l=0.5 nf=3
vd12h d12h 0 -1.2
vg12h g12h 0 -0.5
vs12h s12h 0 0
vb12h b12h 0 0.0009
x13l d13l g13l s13l b13l sky130_fd_pr__pfet_01v8 w=6 l=0.5 nf=3
vd13l d13l 0 0.6
vg13l g13l 0 -1.2
vs13l s13l 0 0
vb13l b13l 0 1.0001
x13m d13m g13m s13m b13m sky130_fd_pr__pfet_01v8 w=6 l=0.5 nf=3
vd13m d13m 0 0.6
vg13m g13m 0 -1.2
vs13m s13m 0 0
vb13m b13m 0 1
x13h d13h g13h s13h b13h sky130_fd_pr__pfet_01v8 w=6 l=0.5 nf=3
vd13h d13h 0 0.6
vg13h g13h 0 -1.2
vs13h s13h 0 0
vb13h b13h 0 0.9999
x14l d14l g14l s14l b14l sky130_fd_pr__pfet_01v8 w=6 l=0.5 nf=3
vd14l d14l 0 1.2
vg14l g14l 0 -1.8
vs14l s14l 0 0
vb14l b14l 0 1.5001
x14m d14m g14m s14m b14m sky130_fd_pr__pfet_01v8 w=6 l=0.5 nf=3
vd14m d14m 0 1.2
vg14m g14m 0 -1.8
vs14m s14m 0 0
vb14m b14m 0 1.5
x14h d14h g14h s14h b14h sky130_fd_pr__pfet_01v8 w=6 l=0.5 nf=3
vd14h d14h 0 1.2
vg14h g14h 0 -1.8
vs14h s14h 0 0
vb14h b14h 0 1.4999
x15l d15l g15l s15l b15l sky130_fd_pr__nfet_g5v0d10v5 w=6 l=1 nf=2
vd15l d15l 0 0.05
vg15l g15l 0 1.2
vs15l s15l 0 0
vb15l b15l 0 -0.0011
x15m d15m g15m s15m b15m sky130_fd_pr__nfet_g5v0d10v5 w=6 l=1 nf=2
vd15m d15m 0 0.05
vg15m g15m 0 1.2
vs15m s15m 0 0
vb15m b15m 0 -0.001
x15h d15h g15h s15h b15h sky130_fd_pr__nfet_g5v0d10v5 w=6 l=1 nf=2
vd15h d15h 0 0.05
vg15h g15h 0 1.2
vs15h s15h 0 0
vb15h b15h 0 -0.0009
x16l d16l g16l s16l b16l sky130_fd_pr__nfet_g5v0d10v5 w=6 l=1 nf=2
vd16l d16l 0 0.6
vg16l g16l 0 0.9
vs16l s16l 0 0
vb16l b16l 0 -0.5001
x16m d16m g16m s16m b16m sky130_fd_pr__nfet_g5v0d10v5 w=6 l=1 nf=2
vd16m d16m 0 0.6
vg16m g16m 0 0.9
vs16m s16m 0 0
vb16m b16m 0 -0.5
x16h d16h g16h s16h b16h sky130_fd_pr__nfet_g5v0d10v5 w=6 l=1 nf=2
vd16h d16h 0 0.6
vg16h g16h 0 0.9
vs16h s16h 0 0
vb16h b16h 0 -0.4999
x17l d17l g17l s17l b17l sky130_fd_pr__nfet_g5v0d10v5 w=6 l=1 nf=2
vd17l d17l 0 1.8
vg17l g17l 0 1.2
vs17l s17l 0 0
vb17l b17l 0 -0.0011
x17m d17m g17m s17m b17m sky130_fd_pr__nfet_g5v0d10v5 w=6 l=1 nf=2
vd17m d17m 0 1.8
vg17m g17m 0 1.2
vs17m s17m 0 0
vb17m b17m 0 -0.001
x17h d17h g17h s17h b17h sky130_fd_pr__nfet_g5v0d10v5 w=6 l=1 nf=2
vd17h d17h 0 1.8
vg17h g17h 0 1.2
vs17h s17h 0 0
vb17h b17h 0 -0.0009
x18l d18l g18l s18l b18l sky130_fd_pr__nfet_g5v0d10v5 w=6 l=1 nf=2
vd18l d18l 0 1.8
vg18l g18l 0 1.8
vs18l s18l 0 0
vb18l b18l 0 -0.9001
x18m d18m g18m s18m b18m sky130_fd_pr__nfet_g5v0d10v5 w=6 l=1 nf=2
vd18m d18m 0 1.8
vg18m g18m 0 1.8
vs18m s18m 0 0
vb18m b18m 0 -0.9
x18h d18h g18h s18h b18h sky130_fd_pr__nfet_g5v0d10v5 w=6 l=1 nf=2
vd18h d18h 0 1.8
vg18h g18h 0 1.8
vs18h s18h 0 0
vb18h b18h 0 -0.8999
x19l d19l g19l s19l b19l sky130_fd_pr__nfet_g5v0d10v5 w=6 l=1 nf=2
vd19l d19l 0 1.2
vg19l g19l 0 0.5
vs19l s19l 0 0
vb19l b19l 0 -0.0011
x19m d19m g19m s19m b19m sky130_fd_pr__nfet_g5v0d10v5 w=6 l=1 nf=2
vd19m d19m 0 1.2
vg19m g19m 0 0.5
vs19m s19m 0 0
vb19m b19m 0 -0.001
x19h d19h g19h s19h b19h sky130_fd_pr__nfet_g5v0d10v5 w=6 l=1 nf=2
vd19h d19h 0 1.2
vg19h g19h 0 0.5
vs19h s19h 0 0
vb19h b19h 0 -0.0009
x20l d20l g20l s20l b20l sky130_fd_pr__nfet_g5v0d10v5 w=6 l=1 nf=2
vd20l d20l 0 -0.6
vg20l g20l 0 1.2
vs20l s20l 0 0
vb20l b20l 0 -1.0001
x20m d20m g20m s20m b20m sky130_fd_pr__nfet_g5v0d10v5 w=6 l=1 nf=2
vd20m d20m 0 -0.6
vg20m g20m 0 1.2
vs20m s20m 0 0
vb20m b20m 0 -1
x20h d20h g20h s20h b20h sky130_fd_pr__nfet_g5v0d10v5 w=6 l=1 nf=2
vd20h d20h 0 -0.6
vg20h g20h 0 1.2
vs20h s20h 0 0
vb20h b20h 0 -0.9999
x21l d21l g21l s21l b21l sky130_fd_pr__nfet_g5v0d10v5 w=6 l=1 nf=2
vd21l d21l 0 -1.2
vg21l g21l 0 1.8
vs21l s21l 0 0
vb21l b21l 0 -1.5001
x21m d21m g21m s21m b21m sky130_fd_pr__nfet_g5v0d10v5 w=6 l=1 nf=2
vd21m d21m 0 -1.2
vg21m g21m 0 1.8
vs21m s21m 0 0
vb21m b21m 0 -1.5
x21h d21h g21h s21h b21h sky130_fd_pr__nfet_g5v0d10v5 w=6 l=1 nf=2
vd21h d21h 0 -1.2
vg21h g21h 0 1.8
vs21h s21h 0 0
vb21h b21h 0 -1.4999
x22l d22l g22l s22l b22l sky130_fd_pr__pfet_g5v0d10v5 w=5 l=0.8
vd22l d22l 0 -0.05
vg22l g22l 0 -1.2
vs22l s22l 0 0
vb22l b22l 0 0.0011
x22m d22m g22m s22m b22m sky130_fd_pr__pfet_g5v0d10v5 w=5 l=0.8
vd22m d22m 0 -0.05
vg22m g22m 0 -1.2
vs22m s22m 0 0
vb22m b22m 0 0.001
x22h d22h g22h s22h b22h sky130_fd_pr__pfet_g5v0d10v5 w=5 l=0.8
vd22h d22h 0 -0.05
vg22h g22h 0 -1.2
vs22h s22h 0 0
vb22h b22h 0 0.0009
x23l d23l g23l s23l b23l sky130_fd_pr__pfet_g5v0d10v5 w=5 l=0.8
vd23l d23l 0 -0.6
vg23l g23l 0 -0.9
vs23l s23l 0 0
vb23l b23l 0 0.5001
x23m d23m g23m s23m b23m sky130_fd_pr__pfet_g5v0d10v5 w=5 l=0.8
vd23m d23m 0 -0.6
vg23m g23m 0 -0.9
vs23m s23m 0 0
vb23m b23m 0 0.5
x23h d23h g23h s23h b23h sky130_fd_pr__pfet_g5v0d10v5 w=5 l=0.8
vd23h d23h 0 -0.6
vg23h g23h 0 -0.9
vs23h s23h 0 0
vb23h b23h 0 0.4999
x24l d24l g24l s24l b24l sky130_fd_pr__pfet_g5v0d10v5 w=5 l=0.8
vd24l d24l 0 -1.8
vg24l g24l 0 -1.2
vs24l s24l 0 0
vb24l b24l 0 0.0011
x24m d24m g24m s24m b24m sky130_fd_pr__pfet_g5v0d10v5 w=5 l=0.8
vd24m d24m 0 -1.8
vg24m g24m 0 -1.2
vs24m s24m 0 0
vb24m b24m 0 0.001
x24h d24h g24h s24h b24h sky130_fd_pr__pfet_g5v0d10v5 w=5 l=0.8
vd24h d24h 0 -1.8
vg24h g24h 0 -1.2
vs24h s24h 0 0
vb24h b24h 0 0.0009
x25l d25l g25l s25l b25l sky130_fd_pr__pfet_g5v0d10v5 w=5 l=0.8
vd25l d25l 0 -1.8
vg25l g25l 0 -1.8
vs25l s25l 0 0
vb25l b25l 0 0.9001
x25m d25m g25m s25m b25m sky130_fd_pr__pfet_g5v0d10v5 w=5 l=0.8
vd25m d25m 0 -1.8
vg25m g25m 0 -1.8
vs25m s25m 0 0
vb25m b25m 0 0.9
x25h d25h g25h s25h b25h sky130_fd_pr__pfet_g5v0d10v5 w=5 l=0.8
vd25h d25h 0 -1.8
vg25h g25h 0 -1.8
vs25h s25h 0 0
vb25h b25h 0 0.8999
x26l d26l g26l s26l b26l sky130_fd_pr__pfet_g5v0d10v5 w=5 l=0.8
vd26l d26l 0 -1.2
vg26l g26l 0 -0.5
vs26l s26l 0 0
vb26l b26l 0 0.0011
x26m d26m g26m s26m b26m sky130_fd_pr__pfet_g5v0d10v5 w=5 l=0.8
vd26m d26m 0 -1.2
vg26m g26m 0 -0.5
vs26m s26m 0 0
vb26m b26m 0 0.001
x26h d26h g26h s26h b26h sky130_fd_pr__pfet_g5v0d10v5 w=5 l=0.8
vd26h d26h 0 -1.2
vg26h g26h 0 -0.5
vs26h s26h 0 0
vb26h b26h 0 0.0009
x27l d27l g27l s27l b27l sky130_fd_pr__pfet_g5v0d10v5 w=5 l=0.8
vd27l d27l 0 0.6
vg27l g27l 0 -1.2
vs27l s27l 0 0
vb27l b27l 0 1.0001
x27m d27m g27m s27m b27m sky130_fd_pr__pfet_g5v0d10v5 w=5 l=0.8
vd27m d27m 0 0.6
vg27m g27m 0 -1.2
vs27m s27m 0 0
vb27m b27m 0 1
x27h d27h g27h s27h b27h sky130_fd_pr__pfet_g5v0d10v5 w=5 l=0.8
vd27h d27h 0 0.6
vg27h g27h 0 -1.2
vs27h s27h 0 0
vb27h b27h 0 0.9999
x28l d28l g28l s28l b28l sky130_fd_pr__pfet_g5v0d10v5 w=5 l=0.8
vd28l d28l 0 1.2
vg28l g28l 0 -1.8
vs28l s28l 0 0
vb28l b28l 0 1.5001
x28m d28m g28m s28m b28m sky130_fd_pr__pfet_g5v0d10v5 w=5 l=0.8
vd28m d28m 0 1.2
vg28m g28m 0 -1.8
vs28m s28m 0 0
vb28m b28m 0 1.5
x28h d28h g28h s28h b28h sky130_fd_pr__pfet_g5v0d10v5 w=5 l=0.8
vd28h d28h 0 1.2
vg28h g28h 0 -1.8
vs28h s28h 0 0
vb28h b28h 0 1.4999
.end
