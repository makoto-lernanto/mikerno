# Mejloŝtonoj de MiKerno

> Stato: 2026-12-20 · Versio de la Cargo-laborloko: 0.10.1
>
> Ĉi tiu dokumento registras kion MiKerno jam atingis, per kio tio estas
> pruvita, kaj kio venas poste. Ĝi estas la inĝeniera taglibro de la projekto,
> dum [README](../README.md) priskribas la nunan staton.

---

## 1. Superrigardo

| ID | Mejloŝtono | Stato | Ĉefa pruvo |
| --- | --- | --- | --- |
| M0 | Laborloko, tri kestoj, konstrua ĉeno | Plenumita | `cargo build --workspace --release` |
| M1 | Du praŝarĝaj protokoloj kaj 32→64-bita eniro | Plenumita | QEMU PVH + Limine/ISO startoj |
| M2 | Praŝarĝa memora mapo kaj bitmapa kadro-alokilo | Plenumita | 7 regionoj, 255 MiB, funkciantaj paĝtabeloj |
| M3 | 4-nivela paĝado kaj propra adresa spaco | Plenumita | CR3-ŝalto, frambufa mapado |
| M4 | GDT, IDT, TSS kaj escepta raportado | Plenumita | sen neatenditaj esceptoj; 100 Hz-vektoro |
| M5 | xAPIC kaj PIT-kalibrita temporizilo | Plenumita | 1000 tikoj en ≈10 s |
| M6 | Frambufo-konzolo kaj COM1 | Plenumita | `1280x800, 32 bitoj/pikselo` (ISO) |
| M7 | Antaŭokupa planisto kaj kuntekstŝanĝo | Plenumita | 3 fadenoj interplektitaj kaj finitaj |
| M8 | Mesaĝa IK kun kapabloj | Plenumita | mesaĝoj liveritaj, fadeno 3 vekita |
| M9 | Kvalita pordego: fmt, clippy, Kani-pruvoj | Plenumita | fmt, clippy, testoj kaj Miri verdaj; 43 Kani-pruvoj sur la produktaj tipoj (`KadraAlokilo` ĵenera laŭ la bitara grando) |
| M10 | Uzantspaca kontrakto (`libmikerno`, `horizonto`) | Plenumita | ABI difinita; `horizonto` plenumiĝas en Ring 3 |
| M11 | Ring 3 kaj sistemvokoj | Plenumita | `int 0x80` el Ring 0 kaj Ring 3, negativaj kazoj, ambaŭ praŝarĝaj vojoj |
| M12 | Per-procesaj adresspacoj | Plenumita | W^X laŭ sekcioj, `CR0.WP`, proceza izolado (spiono `#PF`, viktimo pluvivas), egalaj kadroj |
| M13 | Kerna memoro-firmigo: SMEP, SMAP, KASLR | Plenumita | SMEP, SMAP kaj KASLR pruvitaj per Ring 0-provoj kaj tri startoj |
| M14 | IK-firmigo: objektoj, rajtoj, tempolimoj | Plenumita | Ring 0/Ring 3-scenaroj kaj AC/CR3/EOI-provoj verdaj (ABI 2) |
| M15 | `arm64`-malantaŭo: EL0, ABI 2, `ramfb`, `PAN` | Plenumita | identa piksela haketo sur ambaŭ arkoj |
| M16 | Dormantaj temporiziloj kaj prioritatoj | Plenumita | dormo 100 ms = 10 tikoj; prioritatoj 1:2:4; specimenoj sumo == horloĝo; arm64-stabileco |
| M17 | Konservado, dosiersistemo, ŝelo | Plenumita | `virtio-blk` legas/skribas 64 sektorojn; SNDS (6 dosieroj, 1 dosierujo; PCI kaj MMIO); `SYS_BRK`, `SYS_EXEC` kaj `SYS_LANĜI` en Ring 3; Ligo kun `listi`, `procezoj`, `mortigi`, `ruli`; `virtio-blk` MMIO-vojo funkcias sur `arm64`; `#[allow]`-purgado por M17 plenigita |
| M18 | DI, testoj, plena pruvaro | Plenumita | GitHub Actions verde (fmt, clippy, 71 host-testoj, konstruo, Miri, 43 Kani-pruvoj); ses fazoj 0.8.0–0.8.5, ĉiu kun verda DI kaj ISO el la Eldono |
| M19 | Plena pruvaro kaj 1.0 | Plenumita | Fazo 5: verda DI, kvar validigitaj praŝarĝoj kaj stabila Eldono `v1.0.0` |
| M20 | Aparata izolado: IOMMU, PCI/DMA | Fazoj A (0.10.0) kaj B (0.10.1) efektivigitaj; C–J planitaj | IOMMU-kontrakto, ACPI/FDT-malkovro kaj PCI-identeco; 104 host-testoj |
| M21 | SMP, afineco kaj IPI | Post 1.0; proponitaj akceptkriterioj sube | Du CPU-oj en QEMU sur `x86_64` kaj `arm64`; IPI, TLB-forigo kaj samtempa planado validigitaj |
| M22 | ABI 3: kunhava memoro, frambufa kapablo, resursoj | Plenumita (0.10.1) | [ABI-3-K1-K2.md](ABI-3-K1-K2.md): K1, K2, K3 kaj K8; `66d4e32` + `b910826`; 52 Kani-pruvoj, sen aparta ABI 3-QEMU-scenaro |

### 1.1. La `arm64`-ŝpuro (A0–A4), kunfandita en M15

`arm64` disvolviĝis kiel aparta ŝpuro kun fazoj A0–A4. Ĝi estis kunfandita en
`main` la 2026-11-15 kaj fariĝis la mejloŝtono M15 (`0.5.0`); la antaŭe planitaj
M15–M18 translokiĝis al M16–M19 (la tiama numerado; poste M19 kaj M20
interŝanĝiĝis). La plano, la kouplingo al `x86_64` kaj la cela
dosieruja strukturo estas en [ARM.md](ARM.md). Dum la ŝpuro la versio estis
antaŭeldono (`0.4.3-arm.N`).

A0 (arkitektura refaktoro, sen kondutŝanĝo) estas plenumita la 2026-11-14 en
`0.4.3`: `Kunteksto`, `InterrompaKadro` kaj la escepta klasifiko translokiĝis
al la malantaŭo; `SistemvokaKadro`, `FirmigaRaporto` kaj `ELF_MAŜINO` eniris la
fasadon; `privataj_pdptoj` fariĝis `privataj_subtabeloj`. `just kontroli`, la
PVH-vojo kaj la ISO-vojo restas verdaj.

A1 (arm64-skeleto) estas plenumita la 2026-11-14 en `0.4.3-arm.1`: plata
`Image` kun la 64-bajta kapo, EL2→EL1 per `HCR_EL2.RW`, PL011-konzolo,
minimuma FDT-analizilo (memoro, initrd, seria adreso), identeca MMU per
L0/L1-tabeloj kaj PSCI `SYSTEM_OFF`. `just ruli-arm` presas la version, la
memoran linion kaj la serian konzolon, kaj paniko haltigas la maŝinon per
PSCI. `just iso-arm` aldone kunmetas UEFI-booteblan `mikerno-arm.iso` per
Limine 12.9.6 (`BOOTAA64.EFI`); sub UEFI la memora linio venas el la
UEFI-memormapo en `/chosen`, do ĝi raportas konvenan memoron (229 MiB el
256 MiB). La versio estas presata de la kerno, same kiel ĉe `x86_64`. La
`x86_64`-konstruo kaj ties scenaro restas senŝanĝaj.

A2 (arm64) estas plenumita la 2026-11-14 en `0.4.3-arm.2`: la vektora tabelo
`VBAR_EL1` (16 eniroj po 128 bajtoj) kun plena kadro `x0`–`x30`, `ELR_EL1`,
`SPSR_EL1`, `ESR_EL1` kaj `FAR_EL1`; GICv2 (distribuilo `0x0800_0000`,
procesora interfaco `0x0801_0000`, PPI 30, EOI antaŭ la traktilo); la ĝenerala
temporizilo per `CNTFRQ_EL0`/`CNTP_TVAL_EL0` je 100 Hz; `DAIF`-gardo; kaj la
kuntekstŝanĝo de la planisto (`x19`–`x30`, `sp`, `DAIF`, unua eniro per
trampolino). La komuna `kerno::planisto` kaj `interrompo` nun kompiliĝas sur
ambaŭ arkoj per `cfg`-gardoj, sen ŝanĝi la `x86_64`-konduton. La enira stako
translokiĝis ekster `.bss`, do la nula buklo de la eniro ne tuŝas ĝin.
Akcepto (`just ruli-arm`):

```text
[horloĝo] tiko 100
[fadeno 1] 100 tikoj
…
[fadeno 3] vekis fadenon 2 ĉe 501 tikoj
[fadeno 2] vekita ĉe 502 tikoj
…
[fadeno 1] finiĝis post 1000 tikoj
[kerno] fina stato: 3 mortintaj, 0 pretaj, 0 blokitaj; 1000 tikoj
```

A3 (arm64) estas plenumita la 2026-11-15 en `0.4.3-arm.3`: `uzanta.rs` eniras
`EL0` per `eret` (`SPSR_EL1 = EL0t`, `SP_EL0 = stakpinto`, `x0`/`x1` =
reĝimo/identigilo), `sistemvoko.rs` liveras `svc #0` kun `x8` kiel voknumero
kaj `x0`–`x3` kiel argumentoj, kaj la vektora ŝelko dispetĉas `SVC64` al la
komuna `kerno::sistemvoko::voki`. La per-procezaj spacoj havas propran
`TTBR0_EL1`: la kernaj identecaj eroj (`0..4 GiB`) restas kunhavataj, la
uzanta fenestro ricevas privatajn `L2`/`L3`-tabelojn, kaj `horizonto`
konstruiĝas por `aarch64-unknown-none` (ELF-maŝino `183`). La komuna kerno
raportas `TTBR0`-radikon, `EL0t`-eniron kaj uzantajn datenajn abortojn; la
frambufo kaj la APIC/SMAP-provoj restas nur `x86_64`. La `horizonto`-bildo
liveriĝas kiel `-initrd` (`-kernel`-vojo) aŭ kiel ISO-modulo
(`module_path: boot():/horizonto.elf`). Akcepto — la samaj IK-linioj kiel
`x86_64`, inkluzive `-32`, la sekretan paĝon kaj la spionan datenan aborton:

```text
[kerno] horizonto 4 pretas: EL0t, SP_EL0=0x101000000, SPSR=0x0, enirpunkto 0x1000006ec
[eraro] procezo 5: datena aborto ĉe rip=0x0000000100000400, far=0x0000000200001000, esr=0x92000007; la procezo estas mortigata
[memoro] izolado (bone): 64998 kadroj antaŭ, 64998 post
[kerno] fina stato: 5 mortintaj, 0 pretaj, 0 blokitaj; 1000 tikoj
```

Sub UEFI la kadraj nombroj estas pli malgrandaj (`58465`) pro la memoro, kiun
la firmvaro rezervas; la ceteraj linioj kongruas. La `x86_64`-konstruo kaj
ties scenaro restas senŝanĝaj, kaj `fmt`, `clippy` (ambaŭ celoj) kaj
`cargo build --workspace --release` estas verdaj.

A4 (arm64) estas plenumita la 2026-11-15 en `0.4.3-arm.4`: `fw_cfg.rs` legas
la dosierujon de `fw_cfg`, trovas `etc/ramfb` kaj skribas per DMA 28-bajtan
`RAMFBCfg` (1280×800, `XR24`, paŝo 5120) al kontiguaj, identece mapitaj
kadroj; `ekrano` liveras la pikselan fiksaĵon (`testi_pikseloj`: gradiento,
teksto kaj FNV-1a 64-haketo); `PXN`/`UXN` kaj `PAN` estas ŝaltataj, kaj la
vektora ŝelko raportas `PAN`-malobservon. La FDT-analizilo nuligas la
`reg`-staton ĉe ĉiu nodkomenco, do la PL011 ne plu heredas la `fw_cfg`-adreson.
La akcepto estas la identa frambufa haketo sur ambaŭ arkoj:

```text
[kerno] PAN subtenata: jes
[kerno] frambufo 1280x800, 32 bitoj/pikselo
[ekrano] piksela fiksaĵo 1280x800, 32 bitoj/pikselo, tiparo 12x24; haketo 0xecf1f6dbe1421575
[eraro] PAN-malobservo: EL1 provis legi uzantan paĝon ĉe 0x0000000100000000 (esr=0x9600000f)
```

`just ruli-arm` (plata `Image`) kaj `just ruli-iso-arm` (Limine + AAVMF) liveras
la saman haketon kiel la `x86_64`-ISO. La ISO-vojo implicite uzas
`cortex-a76`, ĉar AAVMF 2025.11 blokiĝas sub TCG kun `-cpu max`.

### 1.2. Grando de la Ring 0-kodo

`bash tools/kodlinioj.sh --linio` mezuras la Ring 0-fonton (`mikerno/src` kaj
`kernologiko/src`, `*.rs`) antaŭ ĉiu komito. «Kodo» malatentas malplenajn kaj
komentajn liniojn; la blokoj `#[cfg(test)]` restas ekster la nombro, ĉar ili ne
eniras la kernan bildon.

| Dato | Versio | Dosieroj | Linioj | Kodo | Komento | Malplena |
| --- | --- | --- | --- | --- | --- | --- |
| 2026-11-14 | 0.4.3-arm.1 | 41 | 8792 | 6780 | 1143 | 869 |
| 2026-11-14 | 0.4.3-arm.2 | 45 | 9511 | 7343 | 1224 | 944 |
| 2026-11-15 | 0.4.3-arm.3 | 47 | 10238 | 7903 | 1334 | 1001 |
| 2026-11-15 | 0.4.3-arm.4 | 48 | 10731 | 8239 | 1455 | 1037 |
| 2026-11-15 | 0.5.0 | 48 | 11818 | 9048 | 1669 | 1101 |
| 2026-11-16 | 0.6.0 | 49 | 12167 | 9334 | 1704 | 1129 |
| 2026-11-16 | 0.6.0 | 49 | 12167 | 9333 | 1705 | 1129 |
| 2026-11-16 | 0.6.0 | 49 | 12172 | 9331 | 1710 | 1131 |
| 2026-11-16 | 0.6.0 | 49 | 12172 | 9331 | 1710 | 1131 |
| 2026-11-16 | 0.6.1 | 49 | 12394 | 9543 | 1703 | 1148 |
| 2026-11-16 | 0.6.1 | 49 | 12394 | 9543 | 1703 | 1148 |
| 2026-11-16 | 0.6.1 | 49 | 12394 | 9543 | 1703 | 1148 |
| 2026-11-16 | 0.6.2 | 49 | 12536 | 9673 | 1704 | 1159 |
| 2026-11-16 | 0.6.2 | 49 | 12554 | 9687 | 1707 | 1160 |
| 2026-11-16 | 0.6.2 | 49 | 12554 | 9687 | 1707 | 1160 |
| 2026-11-16 | 0.7.0 | 54 | 13568 | 10549 | 1753 | 1266 |
| 2026-11-17 | 0.7.0 | 54 | 13568 | 10549 | 1753 | 1266 |
| 2026-11-17 | 0.7.0 | 54 | 13568 | 10549 | 1753 | 1266 |
| 2026-11-18 | 0.7.1 | 55 | 14043 | 10972 | 1771 | 1300 |
| 2026-11-18 | 0.7.1 | 55 | 14042 | 10971 | 1771 | 1300 |
| 2026-11-18 | 0.7.1 | 55 | 14042 | 10971 | 1771 | 1300 |
| 2026-11-19 | 0.7.2 | 56 | 14345 | 11204 | 1818 | 1323 |
| 2026-11-19 | 0.7.2 | 56 | 14345 | 11204 | 1818 | 1323 |
| 2026-11-19 | 0.7.2 | 56 | 14345 | 11204 | 1818 | 1323 |
| 2026-11-19 | 0.7.3 | 56 | 14977 | 11705 | 1915 | 1357 |
| 2026-11-19 | 0.7.3 | 56 | 14977 | 11705 | 1915 | 1357 |
| 2026-11-19 | 0.7.3 | 56 | 14977 | 11705 | 1915 | 1357 |
| 2026-11-20 | 0.7.4 | 56 | 14988 | 11727 | 1904 | 1357 |
| 2026-11-20 | 0.7.4 | 56 | 14988 | 11727 | 1904 | 1357 |
| 2026-11-20 | 0.8.0 | 63 | 15143 | 11803 | 1954 | 1386 |
| 2026-11-20 | 0.8.0 | 63 | 15153 | 11810 | 1956 | 1387 |
| 2026-11-20 | 0.8.0 | 63 | 15164 | 11818 | 1958 | 1388 |
| 2026-11-20 | 0.8.0 | 63 | 15194 | 11818 | 1988 | 1388 |
| 2026-11-20 | 0.8.1 | 63 | 15194 | 11818 | 1988 | 1388 |
| 2026-11-20 | 0.8.1 | 63 | 15196 | 11819 | 1989 | 1388 |
| 2026-11-20 | 0.8.1 | 63 | 15196 | 11819 | 1989 | 1388 |
| 2026-11-20 | 0.8.2 | 63 | 15196 | 11819 | 1989 | 1388 |
| 2026-11-20 | 0.8.3 | 63 | 15262 | 11877 | 2005 | 1380 |
| 2026-11-21 | 0.8.4 | 63 | 15261 | 11876 | 2005 | 1380 |
| 2026-11-21 | 0.8.5 | 64 | 15377 | 11962 | 2025 | 1390 |
| 2026-11-21 | 0.8.5 | 64 | 15347 | 11925 | 2034 | 1388 |
| 2026-11-22 | 0.9.0 | 65 | 15646 | 12155 | 2068 | 1423 |
| 2026-11-22 | 0.9.0 | 65 | 15648 | 12155 | 2070 | 1423 |
| 2026-11-24 | 0.9.1 | 66 | 15678 | 12184 | 2070 | 1424 |
| 2026-11-24 | 0.9.2 | 66 | 15678 | 12184 | 2070 | 1424 |
| 2026-11-24 | 0.9.3 | 66 | 15678 | 12184 | 2070 | 1424 |
| 2026-11-24 | 0.9.3 | 66 | 15678 | 12184 | 2070 | 1424 |
| 2026-11-25 | 0.9.3 | 66 | 15678 | 12184 | 2070 | 1424 |
| 2026-11-25 | 0.9.3 | 66 | 15678 | 12184 | 2070 | 1424 |
| 2026-11-27 | 1.0.0 | 66 | 15678 | 12184 | 2070 | 1424 |
| 2026-11-27 | 1.0.0 | 66 | 15678 | 12184 | 2070 | 1424 |
| 2026-12-01 | 0.10.0 | 67 | 15988 | 12372 | 2150 | 1466 |
| 2026-12-20 | 0.10.1 | 67 | 15988 | 12372 | 2150 | 1466 |
| 2026-12-24 | 0.10.1 | 72 | 18705 | 14912 | 2201 | 1592 |
| 2026-12-24 | 0.10.1 | 72 | 18705 | 14912 | 2201 | 1592 |

---

## 2. Plenumitaj mejloŝtonoj

### M0 — Laborloko kaj konstrua ĉeno

**Celo.** Unu Cargo-laborloko kun klara apartigo inter kerno, komuna ABI kaj
uzantspaco, riproduktebla per unu komando.

**Efektivigo.**

- `Cargo.toml` — laborloko kun `mikerno`, `libmikerno`, `horizonto`;
  `edition = "2024"`, `rust-version = "1.85"` (altigita al `1.100` la
  2026-11-13; vidu §4.5), `resolver = "2"`.
- `.cargo/config.toml` — cela triopo `x86_64-unknown-none`, `rust-lld`,
  `relocation-model=pic`, kaj la agordo `runner` al `bash tools/run-qemu.sh` (WSL2/Linux).
- `justfile` — `konstrui-ciujn`, `konstrui-kerno`, `konstrui`, `ruli`,
  `iso`, `ruli-iso`, `kontroli`.
- `build.rs` en la kerno kaj en `horizonto` — ĉiu kesto liveras sian propran
  `linker.ld`, do la kerna skripto ne aplikiĝas al la uzanta bildo.
- `unexpected_cfgs` permesas `cfg(kani)` sen avertoj.

**Pruvo.** `cargo build --workspace --release` finiĝas sen avertoj; la kerno
estas 72 KiB, `horizonto` 12 KiB.

**Resto.** Neniu DI; la konstrua ĉeno estas permana.

---

### M1 — Du praŝarĝaj protokoloj kaj longa reĝimo

**Celo.** La sama kerna bildo ŝarĝiĝu kaj per `qemu -kernel` (Xen-PVH) kaj per
norma ISO (Limine + Multiboot2).

**Efektivigo.** `arkitekturo/x86_64/eniro.rs`:

- Multiboot2-kapo petas memormapon (etikedo 6) kaj 32-bitan frambufon
  (etikedo 5); magio `0x36d7_6289`.
- Xen-PVH-noto `XEN_ELFNOTE_PHYS32_ENTRY`; la eniro ricevas
  `hvm_start_info` en `EBX`; magio `0x336e_c578`.
- 32-bita ŝelko: nuligo de 6 paĝoj, identeca mapo de 4 GiB per 2 MiB paĝoj,
  `CR3`, `CR4.PAE`, `EFER.LME`, `CR0.PG|PE`, GDT, malproksima salto al 64-bita
  kodo.
- `.boot_bss` (paĝtabeloj + 16 KiB stako) estas aparta de `.bss`, ĉar la
  longreĝima eniro nuligas `.bss` uzante tiujn paĝojn.
- La liga skripto metas la bildon je 1 MiB.

**Pruvo.** Ambaŭ vojoj printas la saluton kaj plenumas la plenan testan
scenaron; vidu §4.

**Resto.** La enirŝelko estas 32-bita pro komprenebleco, ne pro neceso; EFI
memstara eniro (sen Limine) ne ekzistas.

---

### M2 — Memora mapo kaj kadro-alokilo

**Celo.** Akiri la fizikan memoran mapon de la praŝarĝilo kaj provizi
kadrojn al la paĝado.

**Efektivigo.**

- `memoro/mod.rs` — regionoj, tipoj (`Uzebla`, `Rezervita`, `Acpi`, `Nvs`,
  `Neuzebla`, `Malŝaltita`, `Pmem`, `Nekonata`), `MemoraMapo`, `EniraInformo`,
  `EniraEraro`.
- `mb2.rs` / `pvh.rs` — analizo de ambaŭ informaj strukturoj, inkluzive de
  memmapo, frambufo, RSDP kaj rezervendaj regionoj.
- `memoro/kadro.rs` — bitaro por 4 GiB (1 048 576 kadroj, 128 KiB da stato).
  Ĉio estas komence okupata; la uzeblaj regionoj estas malmarkitaj; la malalta
  1 MiB, la kerna bildo kaj la praŝarĝaj strukturoj restas rezervitaj.
- `Kadro` portas nur indekson; `aloki()` skanas de monotona `sekva` kaj neniam
  redonas la saman kadron.

**Pruvo.** QEMU raportas 7 regionojn kaj 255 MiB uzeblajn; la paĝtabeloj kaj
frambufa mapado sukcese alokas kadrojn.

**Resto.** Neniu liberigo/Reuzo; neniu NUMA, neniu regiona agordo.

---

### M3 — 4-nivela paĝado kun propra adresa spaco

**Celo.** Anstataŭigi la 2 MiB-identecmapon de la ŝelko per detalaj 4 KiB-paĝoj
kaj ŝalti proprietan `CR3`.

**Efektivigo.** `arkitekturo/x86_64/pagado.rs`:

- `X86AdresaSpaco` posedas radikan kadron; `krei`, `ŝalti`, `mapigi`, `traduki`.
- `PML4 → PDPT → PD → PT`; subaj tabeloj estas alokitaj kaj nuligitaj laŭbezone.
- `traduki` komprenas kaj 4 KiB foliojn kaj 2 MiB grandegajn paĝojn.
- `mapigi` rifuzas nealiniiĝintajn adresojn kaj jam mapitajn foliojn.
- Permesoj (0.2.5): `KERNA_KODO` (R+X), `KERNA_LEGA` (R+NX, ankaŭ por
  `.rodata` kaj moduloj), `KERNA_DATUMOJ` (RW+NX), `SKRIBA` (APIC-MMIO),
  `SKRIBA_SENKAŜE` (frambufo, `PCD`); `CR0.WP` malpermesas skribon al
  nurlegaj folioj ankaŭ el Ring 0.
- `EFER.NXE` estas ŝaltita en `pravalorizi`.

**Pruvo.** Post `CR3`-ŝalto la kerno daŭre uzas la frambufon (ISO) kaj la
APIC-on; neniu paĝa eraro aperas dum la tuta testa scenaro.

**Resto.** La identeca mapo jam respektas W^X laŭ sekcioj (0.2.5), SMEP
(0.3.0) kaj SMAP (0.3.1) baras Ring 0 de uzantaj folioj, kaj KASLR (0.3.2)
hazardigas la kernan bazadreson per ET_DYN-relokado; la per-procesa mapado
venis en M12. IOMMU-izolado restas en M20.

---

### M4 — GDT, IDT, TSS kaj esceptoj

**Celo.** Difini la privilegiajn tablojn por longa reĝimo kaj ricevi
kompreneblajn esceptojn.

**Efektivigo.**

- `gdt.rs` — nula ero, kerna kodo `0x08` (L=1), datumoj `0x10`, TSS `0x18`;
  reŝargo de `CS` per `retfq`.
- `idt.rs` — 256 vektoroj, apartaj ŝablonoj por vektoroj kun erarkodo (8,
  10–14, 17, 21, 29, 30), komuna konservo de 15+1 registroj, Rust-dispetĉo,
  `iretq`. La kongruo kun `InterrompaKadro` estas `const`-asertita.
- `tss.rs` — 104-bajta TSS, `RSP0` al 16 KiB kerna stako, `ltr`.
- `interrompo/mod.rs` — registrado de traktiloj, `InterrompaGardo` por
  `RFLAGS.IF`, escepta raporto kun `CR2` por paĝa eraro.
- La aparata `EOI` estas sendita antaŭ la traktilo (por vektoroj ≥ `0x20`),
  ĉar traktilo rajtas ŝanĝi la kuntekston.

**Pruvo.** Neniu escepto aperas dum la starto; la temporizila vektoro `0x20`
funkcias; `[tss] TR ŝargita` estas printita.

**Resto.** Esceptoj haltigas la sistemon; ne ekzistas rekaptebla paĝa eraro,
demando-paĝado aŭ uzantspaca escepta izolado.

---

### M5 — xAPIC kaj temporizilo

**Celo.** Anstataŭigi la malnovan 8259-PIC-on per la loka APIC kaj havigi
antaŭokupan tikadon.

**Efektivigo.** `apic.rs`, `temporizilo.rs`:

- maski 8259 (`0x21`, `0xA1`), legi `IA32_APIC_BASE`, mapi la MMIO-on,
  ŝalti la APIC-on kun spuria vektoro `0xFF`;
- 100 Hz perioda temporizilo, divido 16;
- kalibrado de la APIC-buso kontraŭ PIT-kanalo 2 dum ≈50 ms; se ĝi
  malsukcesas, uzi la norman 100 MHz-buson (`6 250 000` kalkuloj/s);
- la traktilo nombradas tikojn kaj vokas `planisto::planumi()`.

**Pruvo.** QEMU raportis ≈62,6M kalkulojn/s; `[horloĝo] tiko 1000` kaj
`fina stato ... 1000 tikoj` konfirmas 100 Hz (≈10 s).

**Resto.** Neniu unuopa aŭ dormanta temporizilo, neniu TSC, neniu HPET, neniu
SMP-loka APIC.

---

### M6 — Frambufo-konzolo kaj COM1

**Celo.** Legi la frambufon de Multiboot2 kaj prezenti tekston sen
eksteraj tiparoj.

**Efektivigo.**

- `seria.rs` — COM1, 115200 8N1, FIFO, `\r\n`.
- `ekrano/mod.rs` — 32-bita frambufa konzolo, bitmapaj glifoj desegnitaj pikselo post
  pikselo, kolormaskoj el la frambufa informo, titolo
  «MiKerno: La estonteco nun.», malplenigo ĉe la fundo.
- `ekrano/fonto.rs` kaj `ekrano/fonto/*.bin` — kvar antaŭe rasterigitaj strekoj
  (8×16, 12×24, 16×32, 32×64) derivitaj el **DejaVu Sans Mono**. Ĉiu streko
  havas 111 glifojn: 95 ASCII, la dek du ĉapelitaj Esperantaj literoj (`ĉ Ĉ ĝ Ĝ
  ĥ Ĥ ĵ Ĵ ŝ Ŝ ŭ Ŭ`) kaj la citiloj `« » ‹ ›`. `glifo(tiparo, signo)` liveras
  la glifon; nur signoj mankantaj en la tiparo fariĝas `?`.
- `ekrano/mod.rs::elekti_tiparon` elektas la plej grandan strekon, kiu donas
  almenaŭ 80 kolumnojn kaj 24 vicojn, kun nombro da vicoj plej proksima al 33;
  tiel la teksto ne estas skalata kaj restas akra ĉe ĉiu kutima distingivo.
- La frambufo kaj COM1 nun uzas la saman UTF-8-tekston.
- La strekoj estas generataj per `tools/font/generi.py` (Python 3 + Pillow);
  la DejaVu-permesilo estas en `third_party/dejavu/LICENSE.txt`.

**Pruvo.** La ISO-starto raportas `[kerno] frambufo 1280x800, 32 bitoj/pikselo` kaj la
kerno uzas ĝin sen eraro; laŭ la elekta regulo tio donas 12×24 (106×33). La
2026-11-12 piksela kontrolo per `screendump` de QEMU konfirmis, ke la ĉapelitaj
literoj kaj la kvar citiloj desegniĝas sen interkovro; la glifoj restas 1-bitaj
bitmapoj en 32-bita frambufo sen kontraŭaliasingo. La generilo rifuzas
produkti strekon, se iu glifo elirus sian ĉelon.

**Resto.** Nur 32 bitoj/pikselo, malplenigo anstataŭ rulumo, neniu kursoro aŭ koloraj
atributoj; ne-ASCII-signoj ekster la 16 aldonoj fariĝas `?`.

---

### M7 — Antaŭokupa planisto

**Celo.** Plenumi plurajn fadenojn kun antaŭokupa rondiga planado kaj
kunlabora cedo.

**Efektivigo.** `kerno/planisto.rs`, `kerno/objekto.rs`,
`arkitekturo/x86_64/planado.rs`:

- 8 fadenoj + ripoza fadeno `0`; `Preta`, `Kuranta`, `Blokitaj`, `Mortinta`;
- cirkla preta vico; 10 ms-tikoj;
- kuntekstŝanĝo konservas 18 registreojn; la unua eniro uzas
  `fadeno_trampolino`, kiu ŝaltas `IF` kaj transdonas la id-on;
- `cedi`, `bloki`, `veki`, `morti`, `lanĉi`;
- la ripoza kunteksto konservas sian interrompan kadron sur la stako, do ĝi
  povas reveni tra la dispetĉo kaj `iretq`.

**Pruvo.** La protokolo montras interplektitajn liniojn de la tri fadenoj,
ĉiuj tri finiĝas, la planisto revenas al la ripoza kunteksto, kaj la fina
raporto estas `3 mortintaj, 0 pretaj, 0 blokitaj`.

**Resto.** Neniu prioritato, kvanto, afineco aŭ dormanta stato; fadenoj estas
statikaj kaj havas fiksan id-spacon.

---

### M8 — Mesaĝa IK kun kapabloj

**Celo.** Provizi minimuman, kapablo-bazan mesaĝadon inter fadenoj.

**Efektivigo.** `kerno/ik.rs`:

- `FinaPunkto` kaj `Kapablo`; permesoj `SENDI`, `RICEVI`, `ĈIUJ`;
- `Mesago` kun `tipo` kaj 64-bajta kopiata datumaro;
- unu vico de 16 mesaĝoj por fadeno, FIFO inter la sama fonto;
- `sendi_mesagon` vekas blokitan celon; `ricevi_mesagon(fonto)` blokas;
- ĉiuj operacioj sub `InterrompaGardo`;
- 6 Kani-pruvoj pri la mesaĝujo (enhavo en limoj, plena vico, FIFO, malsamaj
  fontoj, malplena vico, invarianto post forpreno).

**Pruvo.** Fadeno 2 ricevas la praŝarĝan mesaĝon; fadeno 1 sendas al fadeno 3,
kiu vekiĝas kaj printas «vekiĝu, fadeno 3».

**Resto.** Finpunkta id == fadena id; ne ekzistas kapablotabelo, revoko,
tempolimoj, sendblokado aŭ apartaj kernaj objektoj.

---

### M10 — Uzantspaca kontrakto

**Celo.** Fiksi la ABI antaŭ ol efektivigi Ring 3.

**Havigita.**

- `libmikerno` — `no_std`, sen dependaĵoj, `#[repr(C)]` mesaĝoj, kapabloj,
  permesoj, sistemvokaj numeroj (`SENDI=1`, `RICEVI=2`, `SKRIBI=3`, `FINI=4`,
  `CEDI=5`) kaj la registra ABI (`rax`, `rdi`, `rsi`, `rdx`, `r10`,
  `int 0x80`).
- `horizonto` — unua uzanta bildo, ligita super 4 GiB (`0x1_0000_0000`), kun
  `horizonto_komenco`, maldika `biblioteko` kaj propra `linker.ld`.
- La kerno liveras `horizonto` kiel praŝarĝan modulon (Multiboot2 tipo 3 aŭ
  PVH-modlisto) kaj plenumas ĝin en Ring 3 (vidu M11).

---

### M11 — Ring 3 kaj sistemvokoj

**Celo.** Lanĉi `horizonto` en Ring 3 kaj plenumi la unuan sistemvokon.

**Havigita.**

1. GDT/TSS-aranĝo: kerna kodo `0x08`, kernaj datumoj `0x10`, uzantaj datumoj
   DPL3 `0x18`, uzanta kodo DPL3 `0x20`, TSS `0x28`/`0x30` (16 bajtoj).
   `iretq` uzas `CS=0x23` kaj `SS=0x1B`; la aranĝo taŭgas ankaŭ por estonta
   `syscall`/`sysret`.
2. `int 0x80`-pordego kun DPL3 (interrompa pordego `0xEE`), ŝanĝebla interrompa
   kadro kaj EOI limigita al la vektoroj `0x20..0x80`.
3. Sistema dispetĉo kaj la kvin vokoj `SENDI`, `RICEVI`, `SKRIBI`, `FINI`,
   `CEDI`; unueca `Mesago` el `libmikerno`; montrila kontrolo de uzantaj
   bufroj (bildo kaj stako); rezulto en `rax`; `SYS_FINI` neniam revenas.
4. `horizonto` liverata kiel Multiboot2-modulo (tipo 3) aŭ per la PVH-modlisto;
   la ELF64 `PT_LOAD`-segmentoj estas muntitaj super 4 GiB (bazo
   `0x1_0000_0000`), kun 64 KiB da uzanta stako je bazo + 16 MiB kaj la bito
   `U` tra ĉiuj paĝtabelaj niveloj.
5. Transiro per `iretq` (`CS=0x23`, `SS=0x1B`, `RFLAGS=0x202`); per-fadena
   `TSS.RSP0` restis M12-tasko (plenumita en 0.2.2).
6. Ambaŭ praŝarĝaj vojoj kaj la negativaj kazoj el Ring 3 verifitaj.

**Progreso.**

| Dato | Tasko | Versio | Pruvo |
| --- | --- | --- | --- |
| 2026-11-12 | 1. GDT/TSS-aranĝo, `VORTARO.md` | 0.1.0 | QEMU PVH: `TR ŝargita`, neniuj esceptoj |
| 2026-11-12 | 2. DPL3-pordego, ŝanĝebla kadro, EOI-limigo | 0.1.1 | Ring 0-memtesto: konata `-38`, nekonata `-22` |
| 2026-11-12 | 3. Dispetĉo, kvin sistemvokoj, unueca `Mesago`, montrila kontrolo | 0.1.2 | Ring 0-memtesto: `skribo=0`, `nekonata=-2`, `nula=-1`, `troa=-1`, `cedo=0`; fina stato `3 mortintaj` |
| 2026-11-12 | 4. PVH/Multiboot2-modulo, ELF64-ŝargo super 4 GiB, stako, bito `U` | 0.1.3 | Ambaŭ vojoj: bildo `0x100000000..0x10000102c`, enirpunkto `0x100000020`, 8/8 kontroloj `bone`, fina stato `3 mortintaj` |
| 2026-11-12 | 5. `iretq` (`CS=0x23`, `SS=0x1B`, `RFLAGS=0x202`), uzanta fadeno | 0.1.4 | Ambaŭ vojoj: `horizonto: la unua procezo vekis en Ring 3.`, `[planisto] fadeno 4 finiĝis`, fina stato `4 mortintaj`; 0 esceptoj |
| 2026-11-12 | 6. Ambaŭ vojoj kaj negativaj kazoj el Ring 3 | 0.1.5 | `[ring3] negativaj: nekonata=-2, nula=-1, kerna=-1, troa=-1`; bildo `0x100000000..0x100001082`, enirpunkto `0x1000000d0`; 0 esceptoj |

**Akceptkriterioj — pruvitaj.**

- `horizonto` printas `horizonto: la unua procezo vekis en Ring 3.` kaj eliras
  per `fini(0)` sen escepto.
- Post la eliro la planisto revenas al la ripoza kunteksto kaj raportas
  `4 mortintaj, 0 pretaj, 0 blokitaj`.
- `int 0x80` el Ring 3 (`SKRIBI`, `FINI`, negativaj kazoj) kaj el Ring 0
  (memtesto) funkcias.
- Neniu paĝa eraro aŭ `#GP` dum la tuta scenaro (0 `escepto`-linioj).

---

### M12 — Per-procesaj adresspacoj

**Celo.** Izoli uzantajn procezojn: ĉiu procezo havu privatan `PML4`-on, la
kerno restu kunhavata, kaj neniu procezo povu legi la bildon aŭ la datumojn de
alia.

**Taskoj.** Nova `PML4` por ĉiu procezo; kopii la kernan duonon; mapi uzantajn
foliojn nur en la propra spaco; ŝalti `CR3` dum kuntekstŝanĝo; validigi
uzantajn montrilojn; malmapi kaj liberigi kadrojn ĉe eliro.

**Progreso.**

| Dato | Fazo | Versio | Pruvo |
| --- | --- | --- | --- |
| 2026-11-12 | 1. `liberigi`, kaskada `detruu`, provo ĉe starto | 0.2.0 | PVH: `[memoro] liberigo (bone): 65148 kadroj antaŭ, 65148 post`; 0 esceptoj |
| 2026-11-12 | 2. proceza abstrakto, `krei_kunhavantan`, `mapi_uzantan` | 0.2.1 | PVH/ISO: `[procezo] 4: Preta, kerna stako 0x0, kerna mapo kunhavata, uzanta fenestro privata`; 0 esceptoj |
| 2026-11-12 | 3. `CR3`-ŝalto, per-procesa `RSP0`, bildo en la proceza spaco | 0.2.2 | PVH: `kerna stako 0x161d60, PML4 0x204000, kerna mapo kunhavata, bildo nur en la proceza spaco jes`; ISO: PML4 `0x209000`; 0 esceptoj, 1000 tikoj |
| 2026-11-12 | 4. privataj `PDPT`-oj, detruo ĉe `FINI`/`#PF`, reuzoprovo kaj du procezoj | 0.2.3 | PVH: `reuzo (bone): 10 cikloj, 64984 kadroj antaŭ, 64984 post`; `[procezo] 4 detruita: 1 privataj PDPT-oj … 27 kadroj liberigitaj`; `[eraro] procezo 5: paĝa eraro … CR2=0xdeadbeef`; ISO: sama, 64982 kadroj; `fina stato: 5 mortintaj` |
| 2026-11-12 | 5. samtempeco, sekreta paĝo, interproceza izolado | 0.2.4 | PVH: `du procezoj pretaj; unu planista voko`; sama adreso `0x200000000`, id `4`/`5`; `erarkodo=0x4, CR2=0x200001000`; `pluvivas post la spiono`; `izolado (bone): 64979 kadroj antaŭ, 64979 post`; ISO: 64977 egalaj |
| 2026-11-12 | 6. W^X laŭ sekcioj, `CR0.WP`, foliaj permesoj en sistemvokoj | 0.2.5 | PVH/ISO BIOS/ISO UEFI: `[memoro] W^X (bone): .text RX, .rodata R NX, .data/.bss RW NX, modulo R NX`; `enir_rx=true stako_rw=true`; `[eraro] procezo 4: montrilo 0x100001840 … ne havas la postulatan folian permeson`; `[ring3] negativaj: … nurlega=-1`; izolado `64979`, ISO `64977`, UEFI `63507` — ĉiuj egalaj |

**Akceptkriterioj — pruvitaj.**

| Kriterio | Stato | Pruvo |
| --- | --- | --- |
| Du procezoj ne povas legi unu la alian | **Pruvita** | Procezoj `4` kaj `5` kuradas samtempe. Ĉiu mapas sekretan paĝon ĉe la sama virtuala adreso `0x2_0000_0000` sed en malsama kadro: `[ring3] procezo 4 … id 4` kaj `[ring3] procezo 5 … id 5`. La viktimo mapas duan paĝon `0x2_0000_1000`; la spiono legas ĝin kaj ricevas `#PF` (`erarkodo=0x4`, `CR2=0x200001000`). |
| Paĝa eraro en unu procezo ne haltigas la kernon | Pruvita | `[eraro] procezo 5: paĝa eraro …`; la procezo estas mortigata kaj detruata, procezo `4` daŭrigas tra la rondoj `2`–`6`, finiĝas per `SYS_FINI`, kaj la sistemo atingas 1000 tikojn. |
| La kadro-alokilo reuzas liberigitajn kadrojn | Pruvita | `[memoro] reuzo (bone): 10 cikloj, 64979 kadroj antaŭ, 64979 post`; post la scenaro `[memoro] izolado (bone): 64979 kadroj antaŭ, 64979 post` (ISO `64977`, UEFI `63507`). Ĉiu detruo raportas `1 privataj PDPT-oj … 32/33 kadroj liberigitaj`. |
| La kerno kaj uzantspaco respektas W^X | Pruvita | `W^X (bone)` legas la realajn foliajn permesojn: `.text` RX, `.rodata` R NX, datumoj RW NX, moduloj R NX. La ŝargilo rifuzas `W+X` segmenton (`NevalidaWX`); Ring 3 ne povas skribi en la enirpaĝon (`ne havas la postulatan folian permeson`, `nurlega=-1`). |

**Fazo 1 (0.2.0).** `KadraAlokilo::liberigi` malmarkas la biton, nuligas la
kadron kaj retreatigas `sekva`; duobla liberigo estas senefika. `detruu`
malmapas la uzantan fenestron, liberigas la foliojn kaj la paĝtabelojn, kiuj
restas malplenaj, plus la radikan kadron. La forigo estas limigita al
`UZANTA_BAZO..UZANTA_FINO`, ne al la malaltaj 256 PML4-eroj: la identeca mapo
de la unuaj 4 GiB kuŝas en PML4[0], do laŭvorta «nur malaltaj 256 eroj»
forigus ankaŭ la kernajn mapojn. Tabeloj kun kernaj eroj restas, ĉar ili ne
malpleniĝas. Grandega folio en la fenestro kaŭzas `Konflikto` anstataŭ
danĝeran liberigon. Ĉe starto la nukleo kreas provizan spacon, mapas unu paĝon,
detruas ĝin kaj komparas la nombrojn de liberaj kadroj.

**Fazo 2 (0.2.1).** `Procezo` (`kerno/procezo.rs`) kunigas identigilon,
privatan `Spaco`-on, estontan kernan stakpinton kaj staton (`Preta`,
`Kuranta`, `Mortinta`); la tabelo tenas 8 procezojn kaj la nukleo restas
procezo `0`. `Fadeno` portas `procezo`-idon, kaj la planisto spegulas la
statojn. `X86AdresaSpaco::krei_kunhavantan` alokas freŝan PML4-on kaj, por
ĉiu ĉeesta ero, inspektas la suban PDPT-on: eroj kun `U=1` — aŭ eroj, kiuj
kovras parton de la uzanta fenestro — ricevas privatan PDPT-on kun nur la
`U=0`-eroj; la ceteraj PDPT-kadroj estas kunhavataj. Tio kongruas kun la
regulo «dinamike kontroli la biton `U`», sed ne eblas kunhavigi `PML4[0]`:
en MiKerno la fenestro kuŝas sub ĝi, do novaj uzantaj mapoj poluus la fontan
spacon. La protokolo ne uzas `PML4[511]`-rekursion. `mapi_uzantan` kaj
`mapi_uzantan_regionon` (trait `PaĝaTablo`) kontrolas `[UZANTA_BAZO,
UZANTA_FINO)` per `checked_add` kaj devigas `U=1`; la ELF-ŝargilo kaj la
stako nun uzas ilin.

**Decido (starta vojo).** `krei()` restas «freŝa, malplena radiko» por la
nukleo: ĝi estas vokata antaŭ ol ekzistas kerna spaco, dum `CR3` ankoraŭ
montras la praŝarĝilan tabularon kun 2 MiB paĝoj. La kunhava konstruilo do
estas aparta metodo, `krei_kunhavantan(&self, …)`: ĝi ekzakte plenumas la
taskon 2.2 (dinamika identigo de kernaj PDPT-eroj) sen antaŭtempe kunhavigi
la praŝarĝajn tabelojn aŭ perdi la 4 KiB-identecan mapon de la kerno.

**Fazo 3 (0.2.2).** La planisto nun ŝaltas la adresan spacon de la celata
fadeno. `procezo::kerna_stako_pinto` donas al ĉiu procezo propran 16 KiB
kernostakon el statika tabelo `KERNAJ_STAKOJ` en `.bss` (`repr(align(16))`,
pinto = bazo + 16384, 16-bajte aliniiĝinta sed ne paĝe aliniiĝinta); la tabelo
evitas novan kontiguan alokan primitivon kaj la alokilon entute, do ĝi ankaŭ
ne influas la Kani-modelon. La malnova `UZANTA_FADENA_STAKO` forfalis: la uzanta
fadeno ekas sur la proceza kernostako, kies pinton `RSP0` poste reuzas — la
kernaj kadroj estas mortaj post `iretq`. `kerno/mod.rs` registras la kernan
radikon per `procezo::agordi_kernan_spacon`; `procezo::aktivigi(id)` komparas
`arkitekturo::aktiva_adreso_spaco()` kun la celata `radika_adreso()` kaj faras
`mov cr3` nur se ili diferencas, poste `agordi_kernostakon(pinto)` (procezo `0`
revenas al la defaŭlta TSS-stako). `planisto::ŝanĝi` vokas `aktivigi` antaŭ
`ŝalti_kuntekston`; tio estas sekura ĉar ĉiuj fadenaj `Kunteksto`-j, la
planista stato, la kerna bildo kaj la kernostakoj kuŝas en la kerna mapo, kiun
ĉiu proceza spaco kunhavas, kaj `ŝanĝi` ĉiam estas vokata kun `IF=0`.
`uzantspaco::pravalorizi` nun ŝarĝas la ELF-on rekte en la procezan spacon, do
la kerno ne plu gastigas kopion de la bildo; la memtesto de la marko portempe
ŝaltas la procezan `CR3` sub `InterrompaGardo` kaj restarigas la antaŭan
radikon. La starta raporto pruvas la izoladon: la kerna spaco ne havas mapon ĉe
`bilda_komenco`, la proceza havas la kernan mapon kaj la bildon, kaj la nombro
de liberaj kadroj restas egala antaŭ/post la memtesto.

**Fazo 4 (0.2.3).** `detruu` nun liberigas ankaŭ la privatajn `PDPT`-ojn.
`X86AdresaSpaco` tenas 512-bitan bitaron `privataj_pdptoj`, kiun
`kopii_kernajn` plenigas por ĉiu `PML4`-ero, kiun ĝi privatigis. Post la
fenestra liberigo `detruu` trairas nur tiujn indeksojn, forigas la eron el la
radika tabelo kaj redonas la kadron. La kerno ne liberigas blinde la subtableojn
de `PML4[0]`: tie kuŝas la identeca mapo de la unuaj 4 GiB, do `PML4[0]` estas
ĉiam privatigita, sed la `U=0`-eroj en ĝia `PDPT` estas kopioj de la kernaj
mapoj, ne apartenaj kadroj. Se post la fenestra liberigo restus `U=1`-ero,
`detruu` rifuzas per `Konflikto` anstataŭ riski kernan mapon.
`kerno/procezo::detrui` reŝaltas la kernan `CR3` se la proceza estas aktiva —
la nuna kodo kaj la kernaj stakoj kuŝas en la kunhavata kerna mapo — kaj
raportas la antaŭan kaj postan nombrojn de liberaj kadroj. Ĉar MiKerno ne uzas
PCID, tiu `mov cr3` ankaŭ malplenigas la TLB; neniu malnova mapo restas videbla.

La planisto nun detruas la procezon en `morti`: `SYS_FINI` kaj mortiga Ring
3-escepto sekvas la saman vojon. La escepta dispetĉo kontrolas `CS & 3 == 3`
kaj, por vektoro 14 aŭ 13, printas `[eraro] procezo N …` kun `rip`,
`erarkodo` kaj `CR2`, poste vokas `planisto::morti()`; `#PF`/`#GP` el Ring 0
kaj ĉiuj aliaj esceptoj restas fatalaj kaj haltigas la sistemon.

Por pruvi la vojon la praŝarĝo rulas `testi_procezan_reuzon`: dek fojojn
`krei` + `munti` + `detrui` de proceza spaco kun la reala `horizonto`-bildo,
kaj komparas `liberaj()` antaŭ/post (PVH `64979`, ISO `64977` — egalaj).

**Fazo 5 (0.2.4).** La lasta akceptkriterio fermiĝis per du samtempaj procezoj:

1. `UzantaBildo` — la bildaj limoj kaj la enirpunkto — apartenas al `Procezo`
   (`agordi_bildon`, `bildaj_limoj`, `enirpunkto`), ne al tutmonda stato. La
   sistemvoka montrila kontrolo kaj la Ring 3-eniro legas la nunan procezon.
2. La proceza identigilo estas dua `iretq`-argumento (`RSI`), do `horizonto`
   ricevas `(reĝimo, identigilo)`; la kerno transdonas `REĜIMO_SEKRETO` aŭ
   `REĜIMO_SPIONO` en `RDI`.
3. `uzantspaco::mapi_sekreton` alokas freŝan nuligitan kadron, mapas ĝin kiel
   `U=1`-folion ĉe `SEKRETA_ADRESO = 0x2_0000_0000` en ĉiu procezo, kaj skribas
   la magian numeron `0x4D69_4B65_726E_6F21` plus la procezan id-on per la
   identeca mapo. La virtuala adreso samas, la kadroj malsamas — la spiono legas
   sian propran id-on, ne la viktiman.
4. La viktimo krome mapas `SEKRETA_DUA_ADRESO = 0x2_0000_1000`; la spiono ne.
   La legado de la spiono trafas `#PF` (`erarkodo=0x4`, `CR2=0x200001000`).
5. La praŝarĝo preparas ambaŭ procezojn kun interrompoj malŝaltitaj kaj vokas
   `planisto::lanĉi()` unufoje; `horizonto` mem cedas (`SYS_CEDI`), do la
   protokolo interplektiĝas anstataŭ ruli sinsekve. La viktimo printas la
   rondojn `1`–`6`, pluvivas la spionon kaj finiĝas per `SYS_FINI`.
6. Ĉiu elformata linio en Ring 3 uziĝas per unu `SYS_SKRIBI` (256-bajta bufro
   en `horizonto/src/biblioteko.rs`), do linioj ne dispecetiĝas inter la
   procezoj.
7. `[memoro] izolado (bone)` komparas la liberajn kadrojn antaŭ/post la
   scenaro: PVH `64979 = 64979`, ISO `64977 = 64977`; ambaŭ privataj `PDPT`-oj
   kaj ĉiuj folioj revenas al la alokilo.

**Fazo 6 (0.2.5).** La origina Fazo 4-postulo pri W^X fermiĝis:

1. `linker.ld` donas sekciajn limojn (`__kerna_kodo_komenco/fino`,
   `__kerna_rodata_komenco/fino`, `__kerna_datumoj_komenco`, `__kerna_fino`) kaj
   kunigas la `code-model=large`-sekciojn `.ltext`/`.ltext.*` en `.text`; sen
   tio ili fariĝas orfaj kaj finiĝas en la nurlega antaŭkodo.
2. `idente_mapigi` mapas laŭ tiuj limoj: `.text` RX, `.rodata` R NX, `.data`,
   `.bss`, `.boot_bss` kaj la cetera uzebla ĉefmemoro RW NX. La praŝarĝaj moduloj estas
   mapitaj **antaŭ** la identeca mapo kiel R NX, ĉar poste la jam mapitaj folioj
   ne plu ŝanĝiĝas.
3. `PaĝaPermesoj` nun havas `kodo`/`rodata`/`datumoj`-konstantojn kaj
   `permesoj(adreso)`-kontrakton; `testi_w_x` legas la realajn PTE-ojn kaj
   printas `[memoro] W^X (bone)`.
4. `CR0.WP` estas ŝaltita en `pravalorizi`, do eĉ Ring 0 ne povas skribi tra
   nurlega folio.
5. La ELF-ŝargilo rifuzas segmenton, kiu postulas samtempe `W` kaj `X`
   (`ŜargaEraro::NevalidaWX`), kaj donas al skribeblaj folioj `NX`.
6. `SYS_SKRIBI`/`SYS_SENDI` postulas legeblan folion, `SYS_RICEVI` skribeblan;
   `kontroli_uzantan` kontrolas ĉiun folion de la intervalo, ne nur la regionajn
   limojn. Ring 3-provokoj raportas `ne havas la postulatan folian permeson`.
7. `horizonto` aldonas la negativan kazon `SYS_RICEVI` en la enirpaĝon:
   `nurlega=-1`.

---

### M13 — Kerna memoro-firmigo

**Celo.** Firmigi la limon inter Ring 0 kaj Ring 3 kaj malfaciligi la
ekspluaton de konataj kernaj adresoj.

**Efektivigo.** Tri sendependaj tavoloj:

1. **SMEP (0.3.0)** — CPUID-provo, `CR4.SMEP`, malpermesi plenumon de uzantaj
   paĝoj el Ring 0; se la procesoro ne subtenas ĝin, la kerno bone faldas.
2. **SMAP (0.3.1)** — CPUID-provo, `CR4.SMAP`, `STAC`/`CLAC`-fenestroj ĉirkaŭ
   ĉiu kerna aliro al uzantaj bufroj (RAII-gardo `StacGardo`); revizio de
   `SYS_SKRIBI`, `SYS_SENDI` kaj `SYS_RICEVI`.
3. **KASLR (0.3.2)** — la bildo estas ligita kiel ET_DYN
   (`relocation-model=pic`, `-Bsymbolic`) ĉe la sama 1 MiB. La ligilo produktas
   nur `R_X86_64_RELATIVE`-relokojn. `hazardigo` legas la memormapon, elektas
   2 MiB-aliniiĝintan bazon en uzebla ĉefmemoro (≥ 2 MiB, sub 4 GiB, ekster la
   devena bildo, la moduloj, la praŝarĝaj strukturoj kaj la frambufo), kopias
   la bildon per `rep movsb`, aplikas la relokojn al la kopio kaj saltas en ĝin
   per `kerna_salto_al_kopio`. La 64-bita eniro aplikas la relokojn ankaŭ al la
   devena bildo antaŭ la unua Rust-voko, ĉar la ligilo lasas la RELATIVE-celojn
   nulaj (la aldonaĵo estas nur en `.rela.dyn`). La 32-bita ŝelko trovas sian
   bazon per `call`/`pop` kaj uzas nur nombrajn deŝovojn; la praŝarĝa stako
   translokiĝis al `.bss`, ĉar `.boot_text` estas nurlega post la unua
   `CR3`-ŝalto. Ĉiuj limoj (`__kerna_komenco`, `__kerna_fino`,
   `__bss_komenco`, `__bss_fino`, `__rela_komenco`, `__rela_fino`, sekciaj
   limoj) kuŝas ene de sekcioj, do ili ricevas la saman RELATIVE-relokon.
   Sen `RDRAND` la hazardo venas el du `RDTSC`-legoj miksitaj per SplitMix64.
   La kadro-alokilo rezervas ankaŭ la devenan bildon ĉe `origino` ĝis la unua
   `CR3`-ŝalto.

**Progreso.**

| Dato | Fazo | Versio | Pruvo |
| --- | --- | --- | --- |
| 2026-11-13 | 1. SMEP: CPUID-provo, `CR4.SMEP`, Ring 0-provo | 0.3.0 | PVH `-cpu qemu64,+smep,+smap`: `[kerno] SMEP subtenata: jes`, `[kerno] SMEP ŝaltita`, post la 1000 tikoj `[memoro] SMEP-provo … ĉe 0x100000000` kaj `[eraro] SMEP-malobservo … (erarkodo=0x11)`; la tuta M12-scenaro antaŭe verda (`izolado 64980 = 64980`). Sen SMEP (`-cpu qemu64`): `subtenata: ne`, provo preterlasita, 1000 tikoj, neniuj esceptoj |
| 2026-11-13 | 2. SMAP: CPUID-provo, `CR4.SMAP`, `STAC`/`CLAC`-gardo en sistemvokoj kaj ŝargilo | 0.3.1 | PVH `-cpu qemu64,+smep,+smap`: `SMAP subtenata: jes`, `SMAP ŝaltita`, M12 verda (`izolado 64978 = 64978`), Ring 3-linioj kaj `[uzanto] memoro: marko … legita …` pruvas la pozitivan fenestron, fine `[memoro] SMAP-provo … ĉe 0x100000000` kaj `[eraro] procezo 0: SMAP-malobservo … (erarkodo=0x1)`. ISO BIOS `64976 = 64976`, UEFI/OVMF `63506 = 63506`, VirtualBox EFI `60216 = 60216`. Sen la trajtoj (`-cpu qemu64`, VirtualBox): `subtenata: ne`, provo preterlasita, 1000 tikoj, neniuj esceptoj |
| 2026-11-13 | 3. KASLR: ET_DYN, relokebla bildo, hazarda bazo | 0.3.2 | PVH `-cpu qemu64,+smep,+smap`: tri startoj montras `0x5400000`, `0xd200000` kaj `0x3000000`; `[memoro] W^X (bone)` kaj `izolado 64839 = 64839`; ISO BIOS `0x4200000` (`64837 = 64837`), UEFI/OVMF `0x4a00000` (`63367 = 63367`); sen la trajtoj (`-cpu qemu64`) `0x8c00000`, SMEP/SMAP-provo preterlasita, 1000 tikoj |

**Akceptkriterioj — pruvitaj.**

| Kriterio | Stato | Pruvo |
| --- | --- | --- |
| Ring 0 ne povas plenumi uzantan paĝon (SMEP) | **Pruvita** | `[eraro] SMEP-malobservo … (erarkodo=0x11)` post la Ring 0-provo |
| Ring 0 legas uzantan bufron nur en `STAC`-fenestro | **Pruvita** | `[uzanto] memoro: marko … legita …`; sen `STAC` `[eraro] procezo 0: SMAP-malobservo … (erarkodo=0x1)` |
| Du startoj montras malsamajn bazadresojn | **Pruvita** | Tri PVH-startoj: `0x5400000`, `0xd200000`, `0x3000000`; ISO BIOS `0x4200000`, UEFI/OVMF `0x4a00000` |
| Ĉiuj antaŭaj scenaroj restas verdaj | **Pruvita** | `W^X (bone)`, `reuzo (bone): 10 cikloj`, `izolado 64839 = 64839`, 5 fadenoj mortintaj, 1000 tikoj |

**Versioj.** 0.3.0 (SMEP), 0.3.1 (SMAP), 0.3.2 (KASLR).

---

### M15 — `arm64`-malantaŭo (kunfando de la ŝpuro)

**Celo.** La sama kerno, la sama ABI 2 kaj la sama bildo sur `arm64`; nur la
enirmekanismo kaj la registra aranĝo estas platformaj.

**Efektivigo.** Kvar antaŭeldonoj en la branĉo `arm64` (A0–A4) kaj la
kunfando:

- A0 (`0.4.3`, sen kondutŝanĝo) — `Kunteksto`, `InterrompaKadro` kaj la
  escepta klasifiko translokiĝis al la malantaŭo; `SistemvokaKadro`,
  `FirmigaRaporto` kaj `ELF_MAŜINO` eniris la fasadon.
- A1 (`0.4.3-arm.1`) — plata `Image` kun 64-bajta kapo, EL2→EL1 per
  `HCR_EL2.RW`, PL011, minimuma FDT-analizilo, identeca MMU per 1 GiB-blokoj,
  PSCI `SYSTEM_OFF` kaj UEFI-ISO per Limine (`BOOTAA64.EFI`).
- A2 (`0.4.3-arm.2`) — `VBAR_EL1` kun plena kadro, GICv2, ĝenerala
  temporizilo je 100 Hz, `DAIF`-gardo kaj kuntekstŝanĝo.
- A3 (`0.4.3-arm.3`) — `EL0` per `eret`, `svc #0` (`x8` = numero, `x0`–`x3` =
  argumentoj), per-procezaj `TTBR0_EL1`-spacoj kaj ELF-maŝino `183`.
- A4 (`0.4.3-arm.4`) — `ramfb` per `fw_cfg`-DMA, piksela fiksaĵo,
  `PXN`/`UXN`/`PAN` kaj `PAN`-malobserva raporto.
- Kunfando (`0.5.0`, 2026-11-15) — la ABI 2-plena `voki` (kvar argumentoj) en
  ambaŭ eniroj, `#[cfg]`-gardoj por la `x86_64`-nuraj pruvoj (`AC`, `CR3`,
  `EOI`, SMEP/SMAP), `just kontroli` kun `clippy` por `aarch64-unknown-none`,
  kaj la dokumentaro unuigita.

**Pruvo.** Ambaŭ akceptoj estas verdaj; la frambufferio de `arm64` (per
`-kernel` kaj per la UEFI-ISO) kaj la `x86_64`-ISO donas la saman haketon:

```text
[kerno] PAN subtenata: jes
[kerno] frambufo 1280x800, 32 bitoj/pikselo
[ekrano] piksela fiksaĵo 1280x800, 32 bitoj/pikselo, tiparo 12x24; haketo 0xecf1f6dbe1421575
[eraro] PAN-malobservo: EL1 provis legi uzantan paĝon ĉe 0x0000000100000000 (esr=0x9600000f)
```

La `x86_64`-vojoj (PVH kaj ISO) restas senŝanĝaj; `just kontroli` inkluzivas la
`arm64`-lintadon kaj la Kani-pruvojn. Limigoj: SMP, IOMMU, KASLR kaj
Kani-pruvoj por `arm64` ne estas parto de M15 (vidu [ARM.md](ARM.md) §2).

**Versio.** 0.5.0 (kunfando de A0–A4).

---

## 3. Partaj mejloŝtonoj

### M9 — Kvalita pordego
**Celo.** Ĉiu ŝanĝo estu pruvebla per ripeteblaj komandoj.

**Havigita.**

- `cargo fmt --all -- --check` — pura.
- `cargo clippy --workspace --release` — sen avertoj.
- `cargo build --workspace --release` — sukcesa.
- 43 Kani-pruvoj: 6 en `memoro/kadro.rs`, 20 en `kerno/ik.rs`, 9 en
  `kerno/planisto.rs`, 5 en `kerno/vekotemporizilo.rs`, 2 en
  `arkitekturo/x86_64/pagado.rs` kaj 1 en `interrompo/mod.rs`. La unuaj 26
  pruviĝis per Kani 0.68.0 (CBMC 6.11.0) en WSL2 (§4.6); la tuta matrico nun
  ruliĝas en GitHub Actions (§4.7).
- `just kontroli` difinas la formalan pordegon.

**Pruvoj kaj `unwind`-limoj.** La pruvoj grupiĝas laŭ la pruvata tavolo; `—`
signifas la defaŭltan `unwind`-valoron.

| Dosiero | Pruvoj | `unwind` |
| --- | --- | --- |
| `memoro/kadro.rs` | intervalo, preterpaso de uzataj kadroj, duobla liberigo, reuzo, sen duobla alokado, marki/malmarki (sur `KadraAlokilo<8>`) | 70 (krom la lasta) |
| `kerno/ik.rs` | mesaĝujo: ena longo, pleneco, preno, FIFO, FIFO inter fontoj, malpleno | 70/20/20/8/8/— |
| `kerno/ik.rs` | teniloj kaj finpunktoj: kodigo, generacioj, referencoj, libera fendo | —/—/—/20 |
| `kerno/ik.rs` | kapabloj: rajtoj de `SENDI`/`RICEVI`, `DONI`, transproceza izolado | — |
| `kerno/ik.rs` | revoko, premrego, senda bito, fonta filtro | —/—/—/8 |
| `kerno/ik.rs` | tempolimoj: politiko de `r10`, minimuma tiko | — |
| `kerno/vekotemporizilo.rs` | kupo: pinto, elpreno, reenmeto, forigo, nova limdato | 11 |
| `kerno/planisto.rs` | plenumtempo, prioritatoj, cedo, blokado | 12–32 |
| `arkitekturo/x86_64/pagado.rs` | `CR3`-radiko: aliniiĝo kaj masko | — |
| `interrompo/mod.rs` | `EOI` nur por APIC-vektoroj | — |

Tiu tabelo resumas la staton de M9. La nuna, plena katalogo (52 pruvoj, unu
vico por ĉiu `#[kani::proof]`) estas en §3.1.

**Mankanta.** Nenio el la origina celo. La pruvoj ankoraŭ ne kovras la
1M-kadran instancon, sed tio estas limo de la pruvilo, ne duobligo de la
logiko.

**Fermo (2026-11-21).** La `#[cfg(kani)]`-spegulo de `KadraAlokilo` malaperis.
La tipo nun estas ĵenera laŭ la bitara grando
(`KadraAlokilo<const BAJTOJ: usize = BITMAPO_BAJTOJ>`), kaj la ses pruvoj
instancigas `KadraAlokilo<8>` (64 kadroj) kaj alvokas la samajn metodojn, kiujn
la kerno uzas. `liberigi` dividiĝis en publikan vokon kaj privatan
`liberigi_kun`, kiu ricevas la nuligan operacion; la pruvoj transdonas
senefikan nuligon, ĉar CBMC ne modeligas absolutan fizikan skribon.

**Sekva paŝo.** La pruvoj kontraŭ la produktaj tipoj estas faritaj. La formala
pordego restas en GitHub Actions (vidu §4.7), kaj `cargo kani` ne ruliĝas
loke. `miri-kontroli` kovras la unu-testojn de `kernologiko`; `loom` restas
neuzata, ĉar la kerno estas unuprocesora kaj protektas la kritikajn sekciojn
per malŝaltitaj interrompoj. M19 plu pritraktas la `PaĝaTablo`-abstrakcion kaj
la 1.0-eldonon.

### 3.1. Pruvokatalogo (M19 Fazo 3)

La katalogo listigas unu vicon por ĉiu `#[kani::proof]` en la deponejo. La
DI-tasko de ĉiu vico nomiĝas `Formala kontrolo per Kani (<pruvo>)`, kie
`<pruvo>` estas la plena nomo en la dua kolumno. `tools/dokumentaro.sh
--kontroli` komparas la nombron da vicoj kun la nombro da
`#[kani::proof]`-atributoj.

<!-- pruvokatalogo: komenco -->
| # | Pruvo (DI-tasko) | Dosiero | Invarianto |
| --- | --- | --- | --- |
| 1 | `memoro::kadro::kani_proofs::aloki_preterpasas_uzatajn_kadrojn` | `mikerno/src/memoro/kadro.rs` | `aloki` redonas kadron en limoj, preterlasas okupatajn kaj ne redonas la saman kadron dufoje. |
| 2 | `memoro::kadro::kani_proofs::neniom_da_duobla_alokado` | `mikerno/src/memoro/kadro.rs` | Kun unu libera kadro `aloki` redonas ĝin unufoje, poste `None`, kaj `sekva` montras plenan bitaron. |
| 3 | `memoro::kadro::kani_proofs::liberigo_lasas_la_kadron_reuzebla` | `mikerno/src/memoro/kadro.rs` | Liberigo malmarkas nur la celon, retreatigas `sekva` kaj la sekva `aloki` tuj reuzas la kadron. |
| 4 | `memoro::kadro::kani_proofs::duobla_liberigo_estas_senefika` | `mikerno/src/memoro/kadro.rs` | Dua liberigo ne ŝanĝas la bitaron nek `sekva`. |
| 5 | `memoro::kadro::kani_proofs::marki_kaj_malmarki_sen_paniko` | `mikerno/src/memoro/kadro.rs` | `marki` kaj ĝia malo sekurigas la biton sen eliri la bitaron. |
| 6 | `memoro::kadro::kani_proofs::agordi_intervalon_sen_paniko` | `mikerno/src/memoro/kadro.rs` | Arbitraj 64-bitaj limoj ne eliras la bitaron; ĉiu kadro en la intervalo ricevas la petitan staton. |
| 7 | `kerno::ik::kani_proofs::mesaĝa_enhavo_en_limoj` | `mikerno/src/kerno/ik.rs` | `longo()` egalas la longon de `enhavo()` kaj restas sub `MAKSA_MESAGA_LONGO`. |
| 8 | `kerno::ik::kani_proofs::plena_mesagujo_rifuzas` | `mikerno/src/kerno/ik.rs` | Plena mesaĝujo rifuzas per `Plena` sen ŝanĝi `nombro`. |
| 9 | `kerno::ik::kani_proofs::fifo_ordo` | `mikerno/src/kerno/ik.rs` | De la sama fonto la unue sendita mesaĝo unue revenas. |
| 10 | `kerno::ik::kani_proofs::fifo_ordo_inter_fontoj` | `mikerno/src/kerno/ik.rs` | Forpreno de unu fonto ne renversas la ordon de la aliaj fontoj. |
| 11 | `kerno::ik::kani_proofs::fonta_filtro_konservas_fremdajn` | `mikerno/src/kerno/ik.rs` | Filtrila preno forprenas nur kongruan mesaĝon; fremdaj restas kaj revenas sen filtri. |
| 12 | `kerno::ik::kani_proofs::malplena_mesagujo_ricevas_nenion` | `mikerno/src/kerno/ik.rs` | Malplena mesaĝujo redonas `None` sen subtrahi de nulo. |
| 13 | `kerno::ik::kani_proofs::preno_konservas_la_invarianton` | `mikerno/src/kerno/ik.rs` | Post preno `nombro` restas en limoj kaj ĉiuj fendoj ekster ĝi restas malplenaj. |
| 14 | `kerno::ik::kani_tenilo::tenilo_kodigo_roundtrip` | `mikerno/src/kerno/ik.rs` | Valida paro (indekso, generacio) revenas senŝanĝe; generacio `0` kaj indekso super `127` estas rifuzataj. |
| 15 | `kerno::ik::kani_finpunktoj::senda_bito_unuuma` | `mikerno/src/kerno/ik.rs` | La senda bito havas ekzakte unu biton kaj bildigas fadenon `n` al bito `n−1`. |
| 16 | `kerno::ik::kani_finpunktoj::premrego_postulas_plenan_vicon` | `mikerno/src/kerno/ik.rs` | La politiko enmetas dum loko restas, atendigas blokeblan sendanton kaj rifuzas alie nur plenan vicon. |
| 17 | `kerno::ik::kani_finpunktoj::generacio_emeritigas` | `mikerno/src/kerno/ik.rs` | La sekva generacio estas strikte pli granda kaj neniam nula; la fendo emeritiĝas ĉe la 24-bita eluziĝo. |
| 18 | `kerno::ik::kani_finpunktoj::referenco_saturigas` | `mikerno/src/kerno/ik.rs` | La referenckalkulo malaltiĝas per unu kaj saturiĝas ĉe nulo. |
| 19 | `kerno::ik::kani_finpunktoj::revoko_malvalidigas_tenilojn` | `mikerno/src/kerno/ik.rs` | Revoko altigas la generacion, do malnovaj kapabloj ne plu kongruas; neaktiva finpunkto ankaŭ ne kongruas. |
| 20 | `kerno::ik::kani_finpunktoj::libera_fendo_elektita` | `mikerno/src/kerno/ik.rs` | La elekto redonas la unuan liberan fendon; `None` aperas nur kiam neniu fendo estas libera. |
| 21 | `kerno::ik::kani_tempolimoj::tempolima_politiko` | `mikerno/src/kerno/ik.rs` | Ĉiu `u64` havas ekzakte unu signifon; `Tempa` estas nenegativa, suprenrondigita kaj limigita per `u32::MAX`. |
| 22 | `kerno::ik::kani_tempolimoj::tempolimo_ne_nuligas` | `mikerno/src/kerno/ik.rs` | Pozitiva tempolimo sub `u32::MAX` fariĝas `Tempa` kun almenaŭ unu tiko. |
| 23 | `kerno::ik::kani_kapabloj::rajtoj_devigas_sendon` | `mikerno/src/kerno/ik.rs` | Sen `SENDI` la kapablo redonas `NesufiĉajPermesoj`. |
| 24 | `kerno::ik::kani_kapabloj::rajtoj_devigas_ricevon` | `mikerno/src/kerno/ik.rs` | Sen `RICEVI` la kapablo redonas `NesufiĉajPermesoj`. |
| 25 | `kerno::ik::kani_kapabloj::dono_nur_malpligrandigas_rajtajn` | `mikerno/src/kerno/ik.rs` | `DONI` akceptas nur subaron de la fontaj permesoj; la plena aro ĉiam estas donebla. |
| 26 | `kerno::ik::kani_kapabloj::transproceza_tenilo_nevalidas` | `mikerno/src/kerno/ik.rs` | Tenilo el alia proceza tabelo aŭ kun malnova generacio redonas `NevalidaTenilo`. |
| 27 | `kerno::planisto::kani_plenumtempo::tempopecoj_konservas_plenumtikojn` | `mikerno/src/kerno/planisto.rs` | La plenumtikoj sekvas la tempopecojn `1:2:4` (`[0, 2, 4, 8, …]`). |
| 28 | `kerno::planisto::kani_plenumtempo::cedo_ne_kreas_tempon` | `mikerno/src/kerno/planisto.rs` | Cedo ne aldonas plenumtikojn; nur la nuna fadeno havas konton. |
| 29 | `kerno::planisto::kani_plenumtempo::ripozo_kaj_blokado_apartigas_tempon` | `mikerno/src/kerno/planisto.rs` | Ripozo, blokado kaj morto ne akumulas plenumtikojn. |
| 30 | `kerno::planisto::kani_plenumtempo::nur_la_nuna_nombrigilo_ŝanĝiĝas_kaj_saturiĝas` | `mikerno/src/kerno/planisto.rs` | Dum tiko nur la nuna fadeno pliiĝas kaj saturiĝas; la ceteraj restas senŝanĝaj. |
| 31 | `kerno::planisto::kani_prioritatoj::pezaj_tempopecoj_sen_malsatigo` | `mikerno/src/kerno/planisto.rs` | Alta prioritato ricevas duoble de normala kaj kvaroble de malalta sen malsatigi. |
| 32 | `kerno::planisto::kani_prioritatoj::malalta_prioritato_atendas_maksimume_unu_rondon` | `mikerno/src/kerno/planisto.rs` | Malalta prioritato atendas maksimume `MAKSA_PRETA_ATENDO` da tikoj. |
| 33 | `kerno::planisto::kani_prioritatoj::egalprioritataj_rotacias` | `mikerno/src/kerno/planisto.rs` | Egalprioritataj fadenoj rotacias laŭvice kaj determinisme. |
| 34 | `kerno::planisto::kani_prioritatoj::cedo_liberigas_tempopecon` | `mikerno/src/kerno/planisto.rs` | Tuja cedo liberigas la restan tempopecon kaj ne aldonas plenumtikojn. |
| 35 | `kerno::planisto::kani_prioritatoj::blokitaj_ne_kuras_kaj_veko_ne_duobligas` | `mikerno/src/kerno/planisto.rs` | Blokitaj fadenoj ne elektiĝas; veko ne duobligas la pretan eron. |
| 36 | `kerno::vekotemporizilo::kani_proofs::pinto_estas_minimumo` | `mikerno/src/kerno/vekotemporizilo.rs` | Arbitra reenmeto konservas koheran kupon kaj lasas la pinton ĉe la fiksa minimumo `0`. |
| 37 | `kerno::vekotemporizilo::kani_proofs::elpreni_ordonas` | `mikerno/src/kerno/vekotemporizilo.rs` | `elpreni` redonas ĉiujn erojn laŭ ne-malpliiĝanta limdato kaj lasas la kupon kohera kaj malplena. |
| 38 | `kerno::vekotemporizilo::kani_proofs::reenmeto_konservas_la_kupon` | `mikerno/src/kerno/vekotemporizilo.rs` | Reenmeto ĝisdatigas la limdaton sen duobligi la eron; `nombro` restas sama kaj la kupo kohera. |
| 39 | `kerno::vekotemporizilo::kani_proofs::forigo_konservas_la_kupon` | `mikerno/src/kerno/vekotemporizilo.rs` | Forigo redonas la limdaton de la celo kaj lasas la kupon kohera; dua forigo redonas `None`. |
| 40 | `kerno::vekotemporizilo::kani_proofs::forigo_redonas_la_novan_limdaton` | `mikerno/src/kerno/vekotemporizilo.rs` | Forigo post reenmeto redonas la novan limdaton. |
| 41 | `interrompo::kani_proofs::eoi_nur_por_apic_vektoroj` | `mikerno/src/interrompo/mod.rs` | EOI apartenas nur al vektoroj `0x20..0x80`; esceptoj, la sistemvoka vektoro kaj `0xFF` ne estas APIC-vektoroj. |
| 42 | `arkitekturo::x86_64::pagado::kani_proofs::cr3_radiko_estas_paĝe_aliniita` | `mikerno/src/arkitekturo/x86_64/pagado.rs` | La `CR3`-radiko estas paĝe aliniita, maskita kaj ne superas la adresan maskon. |
| 43 | `arkitekturo::x86_64::pagado::kani_proofs::cr3_radiko_forprenas_nur_la_malaltajn_bitojn` | `mikerno/src/arkitekturo/x86_64/pagado.rs` | Por fizika `CR3` sub `2^52` la radiko forprenas nur la malaltajn 12 bitojn kaj konservas la suprajn. |
| 44 | `arkitekturo::x86_64::pagado::kani_proofs::adreso_malkomponiĝas_en_kvar_nivelojn` | `mikerno/src/arkitekturo/x86_64/pagado.rs` | 48-bita adreso malkomponiĝas en kvar 9-bitajn indeksojn; ĉiu indekso estas sub `512` kaj la fenestra kunmeto estas ekzakta. |
| 45 | `arkitekturo::x86_64::pagado::kani_proofs::indekso_kaj_bazo_estas_inversaj` | `mikerno/src/arkitekturo/x86_64/pagado.rs` | Por ĉiuj kvar niveloj `paĝa_indekso(indeksa_bazo(nivelo, i), nivelo) = i`. |
| 46 | `arkitekturo::x86_64::pagado::kani_proofs::permesoj_kaj_eroj_estas_reverseblaj` | `mikerno/src/arkitekturo/x86_64/pagado.rs` | La PTE-bitoj kodas kaj malkodas ĉiujn kvar permesojn, kaj la `W^X`-bitoj kongruas. |
| 47 | `arkitekturo::x86_64::pagado::kani_proofs::politikaj_permesoj_respektas_wx` | `mikerno/src/arkitekturo/x86_64/pagado.rs` | Neniu politika permesaro estas skribebla kaj plenumebla, nek en la permesoj nek en la PTE-bitoj. |
| 48 | `arkitekturo::x86_64::pagado::kani_proofs::ero_konservas_la_aliniiĝon_de_la_fizika_adreso` | `mikerno/src/arkitekturo/x86_64/pagado.rs` | La adresa kampo de PTE konservas 52-bitan aliniitan fizikan adreson. |
| 49 | `arkitekturo::x86_64::pagado::kani_proofs::privataj_subtabeloj_estas_plene_liberigitaj` | `mikerno/src/arkitekturo/x86_64/pagado.rs` | Registrado estas senefika duoble, `nombro` estas `1`, malregistrado malplenigas la registron. |
| 50 | `arkitekturo::komuna::kani_proofs::arm_permesoj_kaj_priskriboj_estas_reverseblaj` | `mikerno/src/arkitekturo/komuna.rs` | La priskriba kodigo kaj malkodigo konservas ĉiujn kvar permesojn kun la paĝa tipo. |
| 51 | `arkitekturo::komuna::kani_proofs::arm_politikaj_permesoj_respektas_wx` | `mikerno/src/arkitekturo/komuna.rs` | Post kodigo kaj malkodigo neniu politika permesaro estas skribebla kaj plenumebla. |
| 52 | `arkitekturo::komuna::kani_proofs::arm_folio_konservas_la_aliniiĝon` | `mikerno/src/arkitekturo/komuna.rs` | arm64-folia priskribo konservas 48-bitan aliniitan fizikan adreson. |
<!-- pruvokatalogo: fino -->

---

## 4. Pruvprotokolo de 2026-11-12

Medio: WSL2 Ubuntu, Rust 1.99.1, QEMU 256 MiB. (La protokolo estis unue
farita sur Windows per Git Bash; la komandoj samas en WSL2.)

### 4.1 Statika kontrolo

| Komando | Rezulto |
| --- | --- |
| `cargo build --workspace --release` | Sukceso, sen avertoj |
| `cargo clippy --workspace --release` | Sukceso, sen avertoj |
| `cargo fmt --all -- --check` | Sen diferencoj |
| `cargo kani --version` | `Kani Rust Verifier 0.68.0 (cargo plugin)`, `CBMC 6.11.0` |
| `just iso` | ISO kreita kaj startita |

### 4.2 PVH-starto

Komando (senkapa QEMU, 25 s):

```sh
qemu-system-x86_64 -kernel target/x86_64-unknown-none/release/mikerno \
  -initrd target/x86_64-unknown-none/release/horizonto \
  -m 256M -serial stdio -display none -no-reboot -no-shutdown
```

Elĉerpaĵo:

```text
[MiKerno] Saluton, mi estas MiKerno v0.2.5!
[kerno] memoro: 7 regionoj, 255 MiB uzeblaj
[kerno] frambufo ne havebla; nur COM1
[memoro] W^X (bone): .text RX, .rodata R NX, .data/.bss RW NX, modulo R NX
[tss] TR ŝargita; kernostako pinto 0x148d90
[temporizilo] kalibrado: 62561224 kalkuloj/s, komenca 625612
[memoro] reuzo (bone): 10 cikloj, 64979 kadroj antaŭ, 64979 post
...
[procezo] 4: Preta, kerna stako 0x138d90, PML4 0x207000, kerna mapo kunhavata, bildo nur en la proceza spaco jes, sekreta paĝo 0x200000000
[kerno] horizonto 4 pretas: CS=0x23, SS=0x1B, RFLAGS=0x202, enirpunkto 0x100001840
[procezo] 5: Preta, kerna stako 0x13cd90, PML4 0x228000, kerna mapo kunhavata, bildo nur en la proceza spaco jes, sekreta paĝo 0x200000000
[kerno] horizonto 5 pretas: CS=0x23, SS=0x1B, RFLAGS=0x202, enirpunkto 0x100001840
[kerno] du procezoj pretaj; unu planista voko
horizonto: procezo vekis en Ring 3.
[eraro] procezo 5: montrilo 0x1000 (longo 8) estas ekster la anoncita regiono
[eraro] procezo 5: montrilo 0x100001840 (longo 96, skriba true) ne havas la postulatan folian permeson
[ring3] negativaj: nekonata=-2, nula=-1, kerna=-1, troa=-1, nurlega=-1
[ring3] procezo 5: sekreta paĝo kongruas (magio 0x4d694b65726e6f21, id 5)
[ring3] procezo 5: spionas la viktimon
horizonto: procezo vekis en Ring 3.
[eraro] procezo 4: montrilo 0x1000 (longo 8) estas ekster la anoncita regiono
[eraro] procezo 4: montrilo 0x100001840 (longo 96, skriba true) ne havas la postulatan folian permeson
[ring3] negativaj: nekonata=-2, nula=-1, kerna=-1, troa=-1, nurlega=-1
[ring3] procezo 4: sekreta paĝo kongruas (magio 0x4d694b65726e6f21, id 4)
[ring3] procezo 4: laboras (fojo 1)
[ring3] procezo 5: legas la duan sekretan paĝon ĉe 0x200001000

[eraro] procezo 5: paĝa eraro ĉe rip=0x00000001000014ce, erarkodo=0x4, CR2=0x0000000200001000; la procezo estas mortigata
[procezo] 5 detruita: 1 privataj PDPT-oj, PML4 0x228000, 32 kadroj liberigitaj
[ring3] procezo 4: laboras (fojo 2)
...
[ring3] procezo 4: laboras (fojo 6)
[ring3] procezo 4: pluvivas post la spiono; finas per SYS_FINI
[procezo] 4 detruita: 1 privataj PDPT-oj, PML4 0x207000, 33 kadroj liberigitaj
[memoro] izolado (bone): 64979 kadroj antaŭ, 64979 post
[kerno] planisto revenis al la ripoza fadeno
...
[kerno] fina stato: 5 mortintaj, 0 pretaj, 0 blokitaj; 1000 tikoj
```

### 4.3 ISO-starto

Komando (BIOS):

```sh
qemu-system-x86_64 -cdrom mikerno.iso -m 256M -serial stdio \
  -display none -no-reboot -no-shutdown
```

Komando (UEFI, OVMF):

```sh
qemu-system-x86_64 -machine q35 \
  -drive if=pflash,format=raw,readonly=on,file=target/edk2-x86_64-code.fd \
  -cdrom mikerno.iso -m 256M -serial stdio -display none \
  -no-reboot -no-shutdown
```

Elĉerpaĵo (BIOS):

```text
[MiKerno] Saluton, mi estas MiKerno v0.2.5!
[kerno] memoro: 7 regionoj, 255 MiB uzeblaj
[kerno] frambufo 1280x800, 32 bitoj/pikselo
[memoro] W^X (bone): .text RX, .rodata R NX, .data/.bss RW NX, modulo R NX
[memoro] reuzo (bone): 10 cikloj, 64977 kadroj antaŭ, 64977 post
...
[procezo] 4: Preta, kerna stako 0x138d90, PML4 0x20f000, … sekreta paĝo 0x200000000
[procezo] 5: Preta, kerna stako 0x13cd90, PML4 0x230000, … sekreta paĝo 0x200000000
[kerno] du procezoj pretaj; unu planista voko
...
[eraro] procezo 5: montrilo 0x100001840 (longo 96, skriba true) ne havas la postulatan folian permeson
[ring3] negativaj: nekonata=-2, nula=-1, kerna=-1, troa=-1, nurlega=-1
[ring3] procezo 4: sekreta paĝo kongruas (magio 0x4d694b65726e6f21, id 4)
[ring3] procezo 5: sekreta paĝo kongruas (magio 0x4d694b65726e6f21, id 5)
[ring3] procezo 5: legas la duan sekretan paĝon ĉe 0x200001000
[eraro] procezo 5: paĝa eraro ĉe rip=0x00000001000014ce, erarkodo=0x4, CR2=0x0000000200001000; la procezo estas mortigata
[procezo] 5 detruita: 1 privataj PDPT-oj, PML4 0x230000, 32 kadroj liberigitaj
...
[ring3] procezo 4: pluvivas post la spiono; finas per SYS_FINI
[procezo] 4 detruita: 1 privataj PDPT-oj, PML4 0x20f000, 33 kadroj liberigitaj
[memoro] izolado (bone): 64977 kadroj antaŭ, 64977 post
[kerno] fina stato: 5 mortintaj, 0 pretaj, 0 blokitaj; 1000 tikoj
```

La UEFI-starto montras la samajn W^X, folipermesajn kaj izoladajn liniojn;
nur la frambufo kaj la liberaj kadroj malsamas (`izolado (bone): 63507
kadroj antaŭ, 63507 post`).

### 4.4 Trovaĵoj de la kontrolo

1. **Dispecetigaj linioj (riparebla).** La unua PVH-starto de 0.2.4 montris
   `[ring3] procezo horizonto: procezo vekis…` — `format_args!` eligis unu
   `SYS_SKRIBI` po fragmento, kaj la alia procezo kuris inter ili. La riparo
   estas 256-bajta bufro en `horizonto/src/biblioteko.rs`, kiu kunigas la tutan
   linion antaŭ unu voko; poste ĉiu linio restas aparta.
2. **Ordo de la scenaro (riparebla).** En la unua versio la viktimo finiĝis
   antaŭ ol la spiono eraris, do la protokolo ne montris ĝian pluvivon. La
   viktimo nun havas ses rondojn kun `SYS_CEDI` kaj la spiono unu antenaŭ la
   fremda legado; la spiono mortas post la dua rondo de la viktimo.
3. **Malaktuala ISO (grava).** Historia trovaĵo de 0.1.x: `iso_root/` kaj
   `mikerno.iso` estas git-ignoritaj, do malnova ISO povas montri malnovan
   version. Oni ĉiam rulu `just iso` post kerna aŭ dokumenta ŝanĝo.
4. **Versio hardkodita (riparita en 0.4.3).** `kerno/mod.rs` kaj
   `mikerno/boot/limine.conf` iam portis la nunan version sendepende. Nun la
   kerno legas `env!("CARGO_PKG_VERSION")`, la menuo ne plu montras version,
   kaj `tools/versio.sh` kontrolas la dokumentojn; la sola fonto restas
   `Cargo.toml`.
5. **Piksela kontrolo nur per `screendump`.** La frambufo estis vidita per
   QEMU `screendump` (2026-11-12): la titolo, la ĉapelitaj literoj kaj la
   citiloj desegniĝas ĝuste. La alta distingivo (16×32/32×64) ne estis provita
   en QEMU; ĝi dependas nur de la sama elekta funkcio, sed meritas apartan
   starton kun pli granda frambufo. La aspekto sur reala aparato ankoraŭ
   ne estas kontrolita.
6. **`just ruli-iso` malfermas SDL-fenestron**; por senkapa kontrolo oni voku
   QEMU rekte aŭ uzu `QEMU_DISPLAY=none`.
7. **Orfaj `.ltext`-sekcioj (grava, 0.2.5).** Kun `code-model=large` LLVM metas
   multajn funkciojn en `.ltext.*`; la unua W^X-mapado lasis ilin ekster
   `.text`, do ili falis en la nurlegan antaŭkodon kaj la unua alvoko trioble
   fuŝis. La riparo kunigas `*(.ltext .ltext.*)` en `.text`; oni kontrolu la
   sekcian aranĝon per `llvm-readobj --sections` post ŝanĝoj de la linker-skripto.

### 4.5 Ripeto per Rust 1.100.0 (2026-11-13)

La minimuma subtenata Rust-versio altiĝis de `1.85` al `1.100`
(`Cargo.toml`, `workspace.package`). La projekto celas unu aktualan eldonilon
kaj ne subtenas malnovajn ilojn, kiujn neniu el la testmedioj uzas.

La tuta laborloko estis rekompilita de nulo per Rust 1.100.0:

| Kontrolo | Rezulto |
| --- | --- |
| `cargo build --workspace --release` | Sukceso en 5,76 s |
| `cargo clippy --workspace --release` | Sukceso, sen avertoj (post riparo de 12 novaj avertoj) |
| `cargo fmt --all -- --check` | Neniu diferenco |
| PVH-starto (`qemu64,+smep,+smap`) | Verda: `KASLR: kerna bazo 0x800000`, `reuzo (bone): 10 cikloj, 64839 kadroj antaŭ, 64839 post`, `izolado (bone): 64839 kadroj antaŭ, 64839 post`, 5 mortintaj fadenoj, `SMAP-malobservo` mortigas nur la Ring 3-procezon |
| ISO-starto (Limine, BIOS, `qemu64,+smep,+smap`) | Verda: `KASLR: kerna bazo 0x7800000`, frambufo `1280x800, 32 bitoj/pikselo`, `izolado (bone): 64837 kadroj antaŭ, 64837 post`, 5 mortintaj fadenoj, 1000 tikoj |

La novaj lintoj estis `manual_is_multiple_of` (9) kaj `collapsible_if` (3); ili
estis riparitaj per `is_multiple_of()` kaj `let`-ĉenoj, do la konduto ne
ŝanĝiĝis. La ISO estis regenerita per la sama ilaro; la Eldona aktivaĵo
`mikerno.iso` (v0.3.2) anstataŭiĝis (SHA-256
`7e8c2fb764cb1e55598fbfa5984d6c21b53e188286fd33453c5ed46df8d1674a`) kaj la
ISO-BIOS-starto pruvas la novan bildon.

### 4.6 Formala pordego per Kani (2026-11-13)

Medio: WSL2 Ubuntu, deponejo kopiita al la hejma dosierujo (ext4; `/mnt/d` estas
9p kaj tro malrapida por la kompilo kaj CBMC), Kani 0.68.0, CBMC 6.11.0.
`just kontroli` vokas
`cargo kani -p mikerno -Z unstable-options --ignore-global-asm`; la lasta
preterlasas la tutmondan `asm!`-eniron de la 64-bita starto, kiun CBMC ne
modelas.

Rezulto: `Complete - 26 successfully verified harnesses, 0 failures, 26 total.`
La kovrado spegulas la mesaĝujon (ena longo, pleneco, FIFO, malpleno), la
tenilan kodigon kaj finpunktajn generaciojn, la kapablajn permesojn kaj
transprocezan izoladon, la revokan invarianton, la premregan politikon kun la
senda bito, la fontan filtron kaj la tempoliman politikon (`u32::MAX` → senfina,
`0` → nebloka, alie `ceil(ms/10)` kun almenaŭ unu tiko). La unuopaj
`unwind`-limoj estas en la tabelo de §3.

**Kial la pruvoj estas skribitaj tiel.** La unua plena rulo malsukcesis per
«CBMC appears to have run out of memory» ĉe `fifo_ordo_inter_fontoj` — ne per
malvera aserto. La kaŭzo estis la SAT-formulo: `Mesago::nova` kopias ĝis 64
bajtojn per buklo, kiun `unwind 70` malvolvas por ĉiu mesaĝo, kaj la vico tenas
16 erojn da 96-bajtaj mesaĝoj. Tri ŝanĝoj tenas la formulon memorebla sen perdi
la pruvatan enhavon:

1. La vicaj pruvoj uzas **malplenan datumaron**: `iu_mesago` fariĝis
   `Mesago::nova(tipo, 0, 0, &[])`. La vica ordo dependas nur de `tipo` kaj de
   la fonto; simbolaj bajtoj de la datumaro nur pligrandigis la formulon.
2. `unwind` malkreskis al **8** en la du FIFO-pruvoj (maksimume tri mesaĝoj kaj
   tri `preni_de`-paŝoj) kaj al **20** kie la pruvo trairas la plenajn 16
   fendojn (`plena_mesagujo_rifuzas`, `preno_konservas_la_invarianton`).
3. `plenlonga_mesago` kun `unwind 70` aparte pruvas la plenan 64-bajtan buferan
   limon, do la malplena datumaro ne malstreĉas tiun garantion.

Post la ŝanĝoj la pinto de CBMC ĉe la antaŭe kadukiĝinta pruvo malaltiĝis de
pli ol 3 GB al malpli ol 1 GB, kaj la tuta pordo fariĝas verda.

### 4.7 Nuba DI kaj forlaso de loka Kani (2026-11-15; reviziita 2026-11-16)

**Kial.** Plena `cargo kani` en WSL2 elĉerpis la memon de la gastiganto kaj
kelkfoje diskonektis la VM-on. La formala pordego translokiĝis al GitHub
Actions; loke oni ne plu rulas Kani-on.

**Konfiguro.** `.github/workflows/di.yml` (`DI`) ruliĝas ĉe `push` al `main`
kaj ĉe `pull_request`, kun nurlega permeso al la deponeja enhavo. Tri taskoj:

- `kontroli-kaj-konstrui` — `actions/checkout@v4`; Rust 1.100.0 per
  `dtolnay/rust-toolchain` kun la komponantoj `clippy`, `rustfmt` kaj
  `llvm-tools-preview` kaj la celoj `x86_64-unknown-none`,
  `aarch64-unknown-none`; `just` per `taiki-e/install-action`; do `just kontroli` (sen Kani) kaj `just konstrui-arm`, kiu ligas la arm64-kernon kaj
  konvertas ĝin al la plata `Image`.
- `kani-pretigi` (`needs: kontroli-kaj-konstrui`) — instalas Rust 1.100.0 kaj Kani,
  do `cargo kani -p mikerno … list --format json`; la plenaj nomoj de la
  pruvoj el `kani-list.json` pasas al la matrico kiel JSON. Ekde Kani 0.69.0
  la listo skribiĝas en `target/kani/kani-list.json`; la tasko legas unue la
  historian lokon en la radiko, poste tiun en `target/kani/`.
- `kani-kontroli` (`needs: kani-pretigi`, matrica, `fail-fast: false`) — unu
  tasko por ĉiu pruvo: `timeout -k 10 600 cargo kani -p mikerno …
  --exact --harness <pruvo>` (10 min por pruvo) sub `timeout-minutes: 30`.
  La protokolo supreniĝas per `actions/upload-artifact@v4` eĉ ĉe malsukceso,
  do blokiĝinta pruvo ne forprenas la rezultojn de la ceteraj.

**Trovitaĵoj.**

- `dtolnay/rust-toolchain` instalas la minimuman profilon; sen eksplicitaj
  `components` mankus `rustfmt` kaj `clippy`, do DI petas ilin eksplicite.
- `just kontroli` lintas la kernon ankaŭ por `aarch64-unknown-none`; tial
  `kontroli-kaj-konstrui` instalas ambaŭ celojn (la Kani-taskoj nur
  `x86_64-unknown-none`). `just kontroli` tamen ne ligas la arm64-kernon, do
  `kontroli-kaj-konstrui` rulas ankaŭ `just konstrui-arm`; `llvm-tools-preview` provizas
  la `rust-objcopy`, kiun `tools/elf-al-image.sh` bezonas.
- La oficiala Kani-ago internŝaltas la defaŭltan ilarĉenon al `stable`; la
  paŝoj antaŭ `just kontroli` kaj `cargo kani` do restarigas `1.100.0`.
- Timita konflikto inter `rust-version = "1.100"` kaj la `nightly` de Kani
  0.68.0 ne okazis; `--ignore-rust-version` ne necesis.
- La elŝuto de la kruda protokolo per la Actions-interfaco rifuziĝis sen administraj
  rajtoj, do la stato de la runo estas legata el la taskaj kaj paŝaj statoj de
  la interfaco.

**Rezulto.** Runo
[#43725539875](https://github.com/makoto-lernanto/mikerno/actions/runs/43725539875)
ĉe komito `7e31929` (2026-11-15): ambaŭ tiamaj taskoj verdaj.
`kontroli-kaj-konstrui` daŭris ≈14 s; `kani-kontroli` ≈2 min 40 s (instalo de Kani
19 s, `just kontroli` 2 min 10 s). La matrico de §4.8 anstataŭigis tiun
unuopaĵan paŝon.

**Nova regulo.** Loke oni ne plu rulas `cargo kani`; WSL2 elĉerpiĝas je
memo. `just kontroli` nun enhavas nur la sen-Kani-ajn kontrolojn de §9.2 kaj
estas loke rulebla; Kani ruliĝas nur en DI, kiel la matrico de §4.8.

### 4.8 Nuligo de la Kani-tasko pro mempremo (2026-11-16)

**Simptomo.** Tri sinsekvaj `kani-kontroli`-taskoj (`just kontroli` ĉe la F1-puŝoj)
finiĝis per `##[error]The runner has received a shutdown signal` kaj «recipe
'verify' was terminated on line 78 by signal 15», 3 min 44 s–7 min 25 s post la
komenco de `just kontroli`. Neniu pruvo malsukcesis per aserto, kaj
`kontroli-kaj-konstrui` restis verda en ≈14 s; la antaŭa verda pordo (29 pruvoj)
daŭris 2 min 15 s.

**Kaŭzo.** La tri novaj kupaj pruvoj generis tro grandan simbolan staton: la
protokolo de la dua provo montras `60420 VCC(s), 23706 remaining after
simplification`, `Runtime Symex: 97.97 s`, kaj la nuligon ≈37 s poste, meze de
la solvado de `reenmeto_kaj_forigo`. La memlimo de `ubuntu-latest` (16 GB)
klarigas la signalon: komparebla Kani-projekto ligis la saman
`shutdown signal`/exit 143 al CBMC-pinto de 11,8 GB
([pulseengine/rivet#839](https://github.com/pulseengine/rivet/issues/839)).
Temas do pri mempremo de la gastiganto, ne pri uzanta nuligo nek pri pruva
regreso.

**Riparo.** Du tavoloj:

- La baza stato de la pruvoj fariĝis determinisma (`BAZAJ`); nur la reenmetaj
  limdatoj restas arbitraj (`u8`), kaj la kontrolo `kohera` restas. Tio
  malgrandigas la simbolan staton de la kupaj pruvoj.
- La Kani-pordo fariĝis matrica: `kani-pretigi` eltiras la pruvliston per
  `cargo kani … list --format json`, kaj `kani-kontroli` rulas unu pruvon por
  tasko kun `timeout -k 10 600` (10 min) sub `timeout-minutes: 30`. Pruvo,
  kiu blokiĝas aŭ konsumas tro da memoro, estas nuligita de `timeout` kaj
  ĝia protokolo supreniĝas kiel artefakto; la ceteraj pruvoj finiĝas sendepende
  (`fail-fast: false`). `just kontroli` restas la loka pordego sen Kani.

**Rezulto.** La unua matrica rulado ([#43819515923](https://github.com/makoto-lernanto/mikerno/actions/runs/43819515923),
komitero `a777e1e`, 2026-11-16) estis tute verda: `kontroli-kaj-konstrui` kaj
`kani-pretigi` sukcesis, kaj ĉiuj 32 pruvoj de la matrico sukcesis en 9 min 17 s
(06:50:15Z–06:59:32Z), kun po unu protokolo `kani-0`…`kani-31` kiel artefakto.
La plej longa pruvo estis `kerno::vekotemporizilo::kani_proofs::reenmeto_kaj_forigo`
(400 s, sub la limo de 600 s); la sekvaj restis sub 90 s
(`fifo_ordo_inter_fontoj` 89 s, `fonta_filtro_konservas_fremdajn` 78 s,
`fifo_ordo` 59 s). La antaŭa, haltigita rulado
([#43815916181](https://github.com/makoto-lernanto/mikerno/actions/runs/43815916181))
estis devige nuligita kaj restas `completed/cancelled`; ĝia modloko ne plu
ĝenas la pordon.

### 4.9 La retejo (2026-11-16)

**Celo.** Prezenti MiKernon per unu memstara paĝo, kiu uzas la samajn FluoU
0.1-ĵetonojn kiel la vidmontraĵo, sen nova koloro, mezuro aŭ materialo.

**Lokoj.**

- `docs/index.html` — la fonta paĝo (Esperanto).
- `docs/retejo.css` — la FluoU-ĵetonoj, la fenestra modelo, la materialoj kaj
  la respondecaj reguloj.
- `docs/retejo.js` — temo, akcentoj, lingva mapado, fenestraj regiloj,
  `Ctrl+E`-Eniro (provizora; estonte `Mito`), logaj langetoj, kopiado kaj la
  movoj.
- `docs/tradukoj/angla.js` — la angla mapada tavolo; la fontaj tekstoj restas
  Esperantaj kaj la ĉina ne eniras la retejan fonton.
- `docs/.nojekyll` — malŝaltas la Ĝekilan antaŭtrakton por la statikaj dosieroj.

**Enhavo.** La paĝo montras la realajn ISO-logojn de ambaŭ arkoj, la
frambufan haketon, la ses tavolojn, la mejloŝtonojn M0–M18, la elŝutojn kun
SHA-256 kaj la FluoU-komponantojn. La versio venas el `data-versio` kaj estas
kontrolata de `tools/versio.sh`; la elŝutaj ligiloj ankaŭ anstataŭigas la
version per JavaScript.

**Publikigo.** La celita adreso estas
[`https://makoto-lernanto.github.io/mikerno/`](https://makoto-lernanto.github.io/mikerno/).
Ĝi bezonas GitHub Pages agordita por publikigi el branĉo, kun branĉo `main` kaj dosierujo
`/docs`; tiu agordo ankoraŭ devas esti ŝaltita en la deponejaj agordoj.

**Kontroloj.** `bash tools/versio.sh --kontroli` kaj loka HTTP-servo liveras
la paĝon kaj la tradukajn dosierojn; la foliumila kontrola trairo restas farebla
sur la publikigita adreso.

**Ligo-komandaro (2026-11-20).** Apud la seria eligo la retejo nun montras
tabelon de la komandoj de Ligo (siatempe 20) kun ekzemplo por ĉiu; la angla
mapado ricevis la samajn tekstojn, kaj `FLUOU.md` §8.3 listigas la ekzemplojn. La
stadioj restas ligitaj al `listi` aŭ `procezoj`. Nur dokumentaro ŝanĝiĝis, do
la ISO-oj ne estis rekonstruitaj.

---

## 5. Venontaj mejloŝtonoj

### M14 — IK-firmigo

**Celo.** Apartigi finpunktojn de fadenoj kaj firmigi la kapablomodelon.

**Taskoj (Fazoj).**

| Fazo | Versio | Enhavo |
| --- | --- | --- |
| 1 | 0.4.0 | ABI 2: `Tenilo` (indekso + generacio), `Permesoj::REVOKI/PLENAJ`, erar-kodoj `-9/-11/-28/-32/-90/-110`, vokoj 6–11 rezervitaj (`-2`), `ABI_VERSIO = 2`; A1-identeca pruvo; 13 Kani-pruvoj |
| 2 | 0.4.1 | `FinaPunktoObjekto`-tabelo `FINAJ_PUNKTOJ`, generacioj, referenckalkulo, minimuma kapablotabelo, `KREI_FINPUNKTON`(6)/`FERMI`(11); malnova vojo per defaulta finpunkto |
| 3 | 0.4.2 | Permes-kontroloj, `DONI`(7), `SENDI`/`RICEVI` transiras al `rdi` = tenilo, du-nivela generacia kontrolo, `KOMENCA_TENILO`; la fonta filtro venas kun `RICEVI_TEMPO` en Fazo 6 |
| 4 | 0.4.3 | `REVOKI`(8) tutfinpunkta, revokaj vekoj `-32`, purigo ĉe proceza detruo, `Result<Mesago, IkEraro>` |
| 5 | 0.4.4 | Plen-vica premrego (sendblokado), identeco, `-90`, `IkStatistiko` |
| 6 | 0.4.5 | `RICEVI_TEMPO`(9)/`SENDI_TEMPO`(10), `Atendo::{Senfina, Nebloka, Tempa}`, absoluta limdato por ĉiu voko, `-110`, `-11` |
| 7 | 0.4.6 | AC/CR3/EOI/ellasa revizio, pruva kompletigo, eldono |

**Decidoj (C1–C16, arbitracio de Fazo 1).**

- **C1.** `Mesago` restas 96 bajtoj; `ricevonto` estos finpunkta identigilo ekde
  Fazo 2 (hodiaŭ ĝi estas la celo-fadeno). Identigilon de la sendinta procezo
  oni aldonu per aparta voko, neniam per nova kampo.
- **C2.** La malnovaj erar-kodoj `-1/-2/-3/-4` restas porĉiam; `-3/-4` estas
  `malrekomenditaj` post M14, sed la konstantoj ne foriĝas. Novaj kodoj nur
  aldoniĝas.
- **C3.** La memorbuĝeto estas **aldona**: forigo de la malnova `MESAGUJOJ`
  kompensas la novajn tabelojn; la neta kresko estas ≤ 20 KiB.
- **C4.** `SENDI`/`RICEVI` ricevos tenilon en `rdi` en Fazo 3; la fonta filtro
  moviĝas al `RICEVI_TEMPO.rdx` (fadena id).
- **C5.** La kerno re-exportas `Permesoj`/`Kapablo` el `libmikerno`; la finpunkta
  objekto nomiĝas `FinaPunktoObjekto`, la tabelo `FINAJ_PUNKTOJ`. Oni ne
  enkonduku sinonimon `Rajtoj`.
- **C6.** La versio havas unu fonton, `[workspace.package] version`; la kerno
  legas ĝin per `env!("CARGO_PKG_VERSION")`, `limine.conf` ne portas version,
  kaj `tools/versio.sh --kontroli` (parto de `just kontroli`) kontrolas la
  dokumentojn.
- **C7.** `ŝanĝi` jam konservas `RFLAGS` (inkl. AC); la AC-aserto restas
  disciplina kaj la kialo estas la `STAC`-vivo, ne la kuntekstŝanĝo.
- **C8.** La kapablotabelo havas 8 liniojn (`[[KapabloEniro; 16]; 8]`); linio
  `0` (kerno) restas ĉiam malplena.
- **C9.** Ne ekzistas novaj plenigaĵoj; testoj pruvas nulan reston de la datumaro
  kaj la identecan transprenon.
- **C10.** Fazo 2 liveras verajn `Tenilo`-jn (minimuma kapablotabelo); Fazo 3
  ŝanĝas `rdi` al tenilo sen duobla modelo.
- **C11.** Montrila kontrolo okazas **antaŭ** tenila kontrolo; la malnovaj
  negativaj valoroj (`nurlega=-1`) restas.
- **C12.** Generacio komenciĝas ĉe `1`; indekso `< 16`; eluzita generacio
  emeritigas la fendon.
- **C13.** Buĝeto: ≈ 27 KiB da finpunktaj vicoj + 2 KiB da kapabloj + ≈ 1 KiB da
  IK-stato, minus ≈ 15 KiB da malnova `MESAGUJOJ` → neta ≈ 15 KiB.
- **C14.** `REVOKI` estas ĉiam tutfinpunkta; `rsi` devas esti `0`; `FERMI` nur
  fermas la lokan tenilon.
- **C15.** `r10 = u32::MAX` senfina; `0` nebloka (`-11`); alie
  `ceil(ms/10)` tikoj kaj `-110`.
- **C16.** `ricevi_mesagon` transiros al `Result<Mesago, IkEraro>` en Fazo 4;
  la shim de Fazo 2 validigos, ĉu la cela fadeno vivas, kaj rifuzos per `-3`.

**Progreso.**

| Dato | Fazo | Versio | Pruvo |
| --- | --- | --- | --- |
| 2026-11-13 | 1. ABI 2: `Tenilo`, permesoj, erar-kodoj, rezervitaj vokoj, A1-testo | 0.4.0 | `[ring3] procezo 4/5: idento (bone): sendinto=4/5 (uzanto asertis 999), ricevonto=4/5, resto_nula=jes`; `tenilo_kodigo_roundtrip`; 13 Kani-pruvoj; `size -A`: `.text` 76159, `.rodata` 50212, `.data` 4496, `.bss` 380928 B (bazo por la buĝeto C3) |
| 2026-11-13 | 2. `FinaPunktoObjekto`, generacioj, referencoj, kapablotabelo, `KREI_FINPUNKTON`(6)/`FERMI`(11), defaŭlta finpunkto | 0.4.1 | `[ik] tabeloj (bone): kreitaj=13, plena=true, fermitaj=13, duobla_fermo=true, nova_generacio=true, malnova_tenilo=true, kerno=true`; `[ring3] procezo 4: finpunktoj (bone): tenilo=1025, fermo=0, duobla=-9, malvalida=-9, nulaj_permesoj=-1, nekonataj_permesoj=-1, rekrea=1281, malnova=-9`; `[ring3] negativaj (F2): celo6=-3, celo0=-3`; `[fadeno 2] ricevis mesaĝon: tipo 1, ricevonto 2 (finpunkta id)`; A1 senŝanĝa; 16 Kani-pruvoj; `size -A`: `.text` 89871, `.rodata` 50724, `.data` 34808, `.bss` 364544 B — ĉefmemora kresko (`.data`+`.bss`) 13928 B ≤ 20 KiB (C3) |
| 2026-11-13 | 3. Permes-kontroloj, `DONI`(7), `SENDI`/`RICEVI` per tenilo, du-nivela kontrolo, `KOMENCA_TENILO` | 0.4.2 | `[ik] rajtoj (bone): sendi per RICEVI-nura → -1, ricevi per SENDI-nura → -1`; `[ik] izolado de kapabloj (bone): procezo 7 uzas tenilon de procezo 6 → -9`; `[ik] dono (bone): rajtoj 0b011 → 0b010, eskalado 0b100 → -1`; `[ring3] procezo 4: rajtoj (bone): sendi_per_ricevi=-1, ricevi_per_sendi=-1`; `[ring3] negativaj (F3): tenilo6=-9, tenilo0=-9`; `[sistemvoko] Ring 0-memtesto: skribo=0, nekonata=-2, nula=-1, troa=-1, cedo=0, krei=-28, doni=-9, fermi=-9`; `[ik] tabeloj`, A1 kaj `finpunktoj` senŝanĝaj; 20 Kani-pruvoj; `size -A`: `.text` 86431, `.rodata` 51288, `.data` 36056, `.bss` 364544 B — ĉefmemora kresko (`.data`+`.bss`) 1248 B (C3) |
| 2026-11-14 | 4. `REVOKI`(8) tutfinpunkta, revokaj vekoj `-32`, purigo ĉe proceza detruo, `Result<Mesago, IkEraro>` | 0.4.3 | `[ik] revoko (bone): sen_revoki=-1, revoko=0, donita=-9, fermo=-9, duobla=-9`; `[fadeno 1] revokis la defaŭltan finpunkton de fadeno 3`; `[fadeno 3] revoka veko (bone): kodo -32`; `[ik] purigo de procezo 4/5: 1 kapabloj liberigitaj, 1 finpunktoj revokitaj`; `[ring3] procezo 4: revoko (bone): argumento=-1, sen_revoki=-1, fermo_sen=0, revoko=0, sendo=-9, fermo=-9, duobla=-9`; `[sistemvoko] Ring 0-memtesto: …, revoki=-9, revok_argumento=-1`; 21 Kani-pruvoj; `size -A`: `.text` 92799, `.rodata` 51808, `.data` 36104, `.bss` 364544 B — ĉefmemora kresko (`.data`+`.bss`) 48 B (C3) |
| 2026-11-14 | 5. Sendblokado ĉe plena vico, masko de sendintoj, `-90`, `IkStatistiko` | 0.4.4 | `[fadeno 1] premrego (bone): 17 mesaĝoj senditaj; la lasta atendis liberan lokon`; `[fadeno 2] premrego (bone): 17 mesaĝoj, idento sendinto=1, ricevonto=2`; `[fadeno 2] sendblokada revoko (bone): enmetitaj=16, kodo=-32`; `[fadeno 3] revokis finpunkton 1; vekas la blokitan sendanton`; `[sistemvoko] Ring 0-memtesto: …, tro_longa=-90`; `[ik] statistiko (bone): senditaj=37, ricevitaj=21, premregoj=2, revokoj=7`; `[kerno] fina stato: 5 mortintaj, 0 pretaj, 0 blokitaj`; 23 Kani-pruvoj; `size -A`: `.text` 99551, `.rodata` 52336, `.data` 36424, `.bss` 364544 B — ĉefmemora kresko (`.data`+`.bss`) 320 B (C3) |
| 2026-11-14 | 6. `RICEVI_TEMPO`(9)/`SENDI_TEMPO`(10), `-110`, `-11`, absoluta limdato | 0.4.5 | `[fadeno 4] tempolimoj (bone): nebloka=-11 (0 tikoj), tempolimo=-110 (5 tikoj), mesaĝo=0/tipo 90, senfina=0/tipo 91`; `[ring3] procezo 5: tempolimoj (bone): nebloka=-11, tempolimo=-110, sendo=0, senfina=0, troa=-1`; `[ring3] procezo 6: tempolimoj (bone): nebloka=-11, tempolimo=-110, sendo=0, senfina=0, troa=-1`; `[memoro] izolado (bone): 64809 kadroj antaŭ, 64809 post`; `[ik] statistiko (bone): senditaj=41, ricevitaj=25, premregoj=2, revokoj=7, tempolimoj=3`; `[kerno] fina stato: 6 mortintaj, 0 pretaj, 0 blokitaj`; 26 Kani-pruvoj; `size -A`: `.text` 102719, `.rodata` 52908, `.data` 36488, `.bss` 380928 B — ĉefmemora kresko (`.data`+`.bss`) 16448 B ≤ 20 KiB (C3) |
| 2026-11-15 | 7. AC/CR3/EOI/ellasa revizio, pruva kompletigo, eldono | 0.4.6 | `[memoro] AC (bone): fermita=true, malfermita=true, interna=true, post_interna=true, fermita_post=true, ŝtelita=true, purigita=true`; `[kerno] gardoj (bone): malŝalto=true, interna=true, restarigo=true (IF antaŭe false)`; `[memoro] CR3 (bone): PCID=malŝaltita, aktiva=0x196000, kongrua=true, aliniita=true`; `[sistemvoko] Ring 0-memtesto: …, tro_longa=-90, sen_eoi=true`; `[apic] EOI (bone): 1000 konfirmoj, 1000 tikoj`; `[memoro] izolado (bone): 64799 kadroj antaŭ, 64799 post`; `[ik] statistiko (bone): senditaj=41, ricevitaj=25, premregoj=2, revokoj=7, tempolimoj=3`; `[kerno] fina stato: 6 mortintaj, 0 pretaj, 0 blokitaj; 1000 tikoj`; PVH kaj ISO startoj verdaj; 29 Kani-pruvoj (3 novaj: `eoi_nur_por_apic_vektoroj`, `cr3_radiko_estas_paĝe_aliniita`, `cr3_radiko_forprenas_nur_la_malaltajn_bitojn`); `size -A`: `.text` 103471, `.rodata` 53476, `.data` 36488, `.bss` 380928 B — ĉefmemora kresko (`.data`+`.bss`) 0 B (C3) |

**Rezultoj de la revizio (Fazo 7).**

- **AC.** `firmigo::testi_ac` pruvas la tutan vivciklon de `StacGardo`: fermita
  antaŭ la unua gardo, malfermita dum ĝi, nedaŭra nestita fenestro, restarigo
  ĉe `Drop`, kaj forigo de `AC`, kiun Ring 3 estus lasinta ŝaltita. La
  interrompa dispetĉo haltas, se `CLAC` ne fermus la fenestron.
- **CR3.** La ISO-starto montris, ke Limine lasas `CR4.PCIDE` (bito 17)
  ŝaltita. `pagado::pravalorizi` nun reŝargas `CR3` kun nula PCID kaj poste
  malŝaltas `PCIDE`; `ŝalti_radikon` haltas, se la bito restus ŝaltita, ĉar la
  modelo «unu radiko = unu TLB-spaco» dependas de ĝi. `testi_cr3` komparas la
  aktivan radikon kun la ĵus konstruita `PML4`.
- **EOI.** `apic::konfirmi` kalkulas la senditajn `EOI`-ojn; la fina raporto
  komparas ilin kun la temporizilaj tikoj. `estas_apic_vektoro` estas pruvita
  por la tuta `usize`-amplekso, do `int 0x80` neniam ricevas `EOI`-on.
- **Ellaso.** `testi_gardojn` pruvas la nestitan `InterrompaGardo`-vojon, kaj
  `Kunhavigita::akiri` dokumentas sian sekurecan invariancon.
- **Grando.** `skribi_formaton` estas `#[inline(never)]`: la novaj diagnozaj
  vokoj alie duobligis la formatigan vojon (`.text` 117007 → 103471 B).

**Akceptkriterioj.** Mesaĝo portas `sendinto`/`ricevonto`; revoko malvalidigas
kapablon kaj vekas la blokitan ricevanton per `-32`; proceza detruo liberigas
ĝiajn kapablojn kaj forprenas ĝiajn finpunktojn; plena vico premegas la
sendanton anstataŭ perdi mesaĝon (nur la ripoza kunteksto ricevas `-4`);
tro longa mesaĝo redonas `-90`; tempolimo vekas la ricevanton per `-110`, nebloka
voko redonas `-11` sen cedi, kaj `r10 = u32::MAX` blokas ĝis mesaĝo aŭ revoko.

---

### M16 — Temporiziloj kaj planado

**Celo.** Dormantaj fadenoj, prioritatoj kaj mezuro de plenumtempo.

**Taskoj.** Unuopa vekotemporizilo (min-kupo), `dormi(md)`, prioritatoj aŭ
loteria planado, statistiko.

**Akceptkriterioj.** Fadeno dormanta 100 ms vekiĝas en tolero; la planisto ne
malsatigas fadenojn; la ripoza kunteksto restas senŝanĝa.

**Fazo 1 (0.6.0).** La dorma vojo funkcias per unuopa min-kupo:

- `Vekotemporizilo` (`kerno/vekotemporizilo.rs`) — kupo de `(limdato, FadenoId)`
  kun `pozicioj`-tabelo por O(log n) enigo, forigo kaj elpreno sen alokado; la
  kapacito estas `MAKSAJ_FADENOJ`. Reenmeto ĝisdatigas la limdaton anstataŭ
  duobligi la eron.
- `Planisto` — la tabelo `limdatoj` anstataŭiĝis per `vekoj`.
  `venkigi_tempolimojn` elprenas ĉiujn limdatojn `≤ nuna tiko` el la pinto,
  mezuras la prokraston kaj vekas la fadenojn. `veki` apartigis
  `veki_sen_limdato`, do veko pro operacio ankaŭ forigas la eron el la kupo.
- `planisto::dormi(millisekundoj)` — `ceil(ms/10)` tikoj en ciklo sub
  `InterrompaGardo`; la ripoza kunteksto estas rifuzata per `false`. Fremda
  veko aŭ tempolimo lasas markon, kiun la ciklo konsumas, do la sekva IK-voko
  ne konfuzas ĝin kun propra limdato.
- `SYS_DORMI = 12` (`rdi` = daŭro en ms), `libmikerno::syscall::dormi`,
  Ring 3-testo en `horizonto`; `ABI_VERSIO` restas `2`.
- `PlanistaStatistiko` (`ŝaltoj`, `limdataj_blokoj`, `vekigoj`,
  `maks_vekprokrasto`) kaj `veturoj` por la fina raporto.
- Kani-pruvoj (nur DI): `pinto_estas_minimumo`, `elpreni_ordonas`,
  `reenmeto_kaj_forigo`.

**`arm64`-stabileco.** La longdaŭra malstabileco de la `arm64`-startoj
montriĝis kiel frambuffera skribo unu vicon preter la fino: ĝi difektis la
`TTBR0`-radikon de procezo 5 kaj kaŭzis esceptan buklon. La kaŭzo estis la
`arm64`-vojo de `skribi_formaton`, kiu — malsimile al la `x86_64`-vojo — ne
malŝaltis interrompojn; la temporizila traktilo do povis skribi en la konzolon
meze de `novlinio`, kiam `y` estis transire egala al `vicoj`. La vojo nun
prenas `InterrompaGardo`, kaj la konzola stato nur ŝanĝiĝas atome.

**Pruvo.**

```text
[fadeno 4] dormo (bone): petitaj 30 ms, pasintaj 4 tikoj (kodo 0)
[fadeno 2] dormo (bone): petitaj 50 ms, pasintaj 5 tikoj (kodo 0)
[fadeno 3] dormo (bone): petitaj 70 ms, pasintaj 7 tikoj (kodo 0)
[fadeno 1] dormo (bone): petitaj 100 ms, pasintaj 10 tikoj (kodo 0)
[ring3] procezo 5: dormo (bone): kodo 0
[ring3] procezo 6: dormo (bone): kodo 0
[planisto] statistiko (bone): ŝaltoj=111, limdataj_blokoj=10, vekigoj=9, maks_vekprokrasto=0 tikoj
[planisto] veturoj: 21 21 19 18; minimumo 18
```

**Akceptkriterioj — pruvitaj.**

| Kriterio | Stato | Pruvo |
| --- | --- | --- |
| Fadeno dormanta 100 ms vekiĝas en tolero | **Pruvita** | `petitaj 100 ms, pasintaj 10 tikoj`; `maks_vekprokrasto=0` |
| La planisto ne malsatigas fadenojn | **Pruvita** | ĉiu testa fadeno veturis ≥ 10 fojojn (la raporto bezonas `minimumo ≥ 10`); observitaj minimumoj 17–18 |
| La ripoza kunteksto restas senŝanĝa | **Pruvita** | `planisto::dormi` redonas `false` por `RIPAZA_ID` (voko `-1`); la ripoza ciklo kaj ĝia stako ne ŝanĝiĝis |

Ripetitaj `arm64`-startoj de la fina bildo (QEMU `virt`, `ramfb`) atingas la
saman finan staton sen escepto; la `x86_64`-vojoj restas senŝanĝaj.

**Versio.** 0.6.0 (Fazo 1).

**Fazo 2 (0.6.1) — prioritata planado.** La preta vico restas FIFO; la
prioritato pezas la tempopecon anstataŭ doni absolutan antaŭecon:

- `Prioritato::{Malalta, Normala, Alta}` en `kerno/objekto.rs` donas respektive
  1, 2 kaj 4 tikojn (nominale 10, 20 kaj 40 ms). Novaj fadenoj defaŭlte havas
  `Normala`; la kerno fiksas la prioritaton antaŭ registrado. Neniu nova
  sistemvoko, loteria planado aŭ SMP-ŝanĝo; `ABI_VERSIO` restas `2`.
- `Planisto.restaj_tikoj` malpliiĝas ĉe temporizila planado. Je elĉerpiĝo la
  nuna fadeno iras al la vosto; `cedi` tuj fordonas la restaĵon. Blokado kaj
  morto tuj elektas alian pretan fadenon, kaj veko aldonas ĉe la vosto sen
  duobligo; ĉiu nova elekto rekomencas la tempopecon.
- Konstante preta fadeno atendas maksimume unu rondon: kun ok fadenoj,
  `MAKSA_PRETA_ATENDO = (8 − 1) × 4 = 28` tikoj. Tio estas limo en regulaj
  planistaj tikoj, ne senkondiĉa murhorloĝa garantio dum interrompoj estas
  malŝaltitaj. Alta prioritato ne povas senlime preterpasi malaltan.
- Limdata veko kaj efektiva kurado estas apartaj: `maks_vekprokrasto` plu
  devas esti ≤ 1 tiko. La dormaj kaj IK-tempolimaj revenprovoj toleras ĝis
  unu preta rondo plus unu tiko; la antaŭa unu-tika revenlimo de Fazo 1 ne
  validas por la novaj tempopecoj. La komenca ISO-provo montris 30-ms dormon
  revenantan post 5 tikoj malgraŭ senprokrasta veko; tio motivis la apartigon.
- La premrega ricevanto atendas la unuan registritan sendblokadon antaŭ ol
  malplenigi la vicon, do la testo ne dependas de la tempopecoj. Kvar kernaj
  fadenoj kun prioritatoj malalta/normala/alta/malalta trapasas barilon sen
  cedo kaj poste laboras dum komuna 32-tika intervalo; sen reala antaŭokupo
  la barilo ne povas pasi.

**Lokaj kontroloj (2026-11-16).** `just kontroli` sukcesis sen Kani: versio,
formato, Clippy por ambaŭ arkitekturoj kaj laborloka konstruo. `just iso` kaj
`just iso-arm` estis rekonstruitaj; QEMU-praŝarĝoj per `x86_64` PVH kaj BIOS-ISO,
`arm64` Image kaj UEFI-ISO ĉiuj atingis la finan staton sen `MALBONE`:

```text
[planisto] prioritata rondo 1:2:4 (bone):
[planisto] maksimuma preta atendo 28 tikoj (bone):
[planisto] egalprioritata ordo (bone):
[planisto] tuja cedo (bone):
[planisto] blokado, ripozo kaj veko (bone):
[fadeno 1] antaŭokupa laboro sen cedo (bone): 4 observitaj tikoj
[fadeno 2] antaŭokupa laboro sen cedo (bone): 8 observitaj tikoj
[fadeno 3] antaŭokupa laboro sen cedo (bone): 16 observitaj tikoj
[fadeno 4] antaŭokupa laboro sen cedo (bone): 4 observitaj tikoj
[fadeno 1] dormo (bone): petitaj 100 ms, pasintaj 10 tikoj (kodo 0)
[ik] statistiko (bone): senditaj=41, ricevitaj=25, premregoj=2, revokoj=7, tempolimoj=3
[kerno] fina stato: 6 mortintaj, 0 pretaj, 0 blokitaj; 1000 tikoj
```

La kvar vojoj raportis `maks_vekprokrasto=0`; la SMAP/PAN-fina provo atingis
la atenditan protektan escepton. `x86_64` uzas `-no-shutdown`, do la testilo
finis QEMU post la fina raporto; `arm64` finiĝis per la kerna halto.

**Formala pordego — sukcesinta.** La rulado
[DI #7](https://github.com/makoto-lernanto/mikerno/actions/runs/43835937076)
por komitero `aa4d933` finiĝis per `completed/success` la 2026-11-16:
39/39 taskoj sukcesis (`kontroli-kaj-konstrui`, `kani-pretigi` kaj 37 Kani-pruvoj),
sen malsukceso aŭ nuligo. La tuta rulado daŭris 10 min 51 s
(09:00:39Z–09:11:30Z).

Ĉiuj kvin novaj determinismaj scenaroj en `planisto::kani_prioritatoj`
sukcesis: `pezaj_tempopecoj_sen_malsatigo`,
`malalta_prioritato_atendas_maksimume_unu_rondon`, `egalprioritataj_rotacias`,
`cedo_liberigas_tempopecon` kaj `blokitaj_ne_kuras_kaj_veko_ne_duobligas`.
Ili kontrolas la montritajn fiksajn statojn (inkluzive ok fadenojn ĉe la plej
longa ronda atendo), ne ĉiujn arbitrajn blokadajn historiojn. La DI-matrico
eltiris ilin aŭtomate; Kani ne estis rulita loke. La formala pordego de
M16 Fazo 2 estas verda.

**Versio.** 0.6.1 (Fazo 2).

**Fazo 3 (0.6.2) — specimena plenumtempokontado.** La restanta M16-celo
«mezuro de plenumtempo» ricevas po-fadenan tik-specimenadon, ne precizan
murhorloĝan mezuron. La prioritata politiko, ABI 2 kaj unuprocesora modelo
restas senŝanĝaj; SMP/IPI ne apartenas al ĉi tiu fazo.

- `Planisto.plenumtikoj` enhavas saturiĝantan `u64`-nombrilon por ĉiu fadeno.
  Ĉiu temporizila voko de `elekti_por_tiko(false)` aldonas unu specimenon al
  la interrompita fadeno antaŭ la elekto de ĝia posteulo. Cedo, registrado,
  blokado, veko kaj morto mem ne aldonas specimenon; `veturoj` plu nombras
  elektojn, ne tempon.
- Indekso 0 inkluzivas la ripozan kaj praŝarĝan kuntekston antaŭ la unua
  planista lanĉo. Blokitaj kaj mortintaj fadenoj konservas siajn nombrojn,
  sed ne ricevas novajn specimenojn dum aliaj kuntekstoj kuras.
- `planisto::plenumtikoj()` kopias la tabelon sub `InterrompaGardo`. La fina
  raporto legas la horloĝon kaj la specimenojn kun interrompoj malŝaltitaj,
  montras ĉiun fadenon kaj kontrolas `sumo == horloĝo`, pozitivan ripozan
  nombron kaj pozitivan nombron por ĉiu el la kvar laborantaj testfadenoj.
- Ambaŭ temporiziloj liveras nominale 100 Hz: unu specimeno reprezentas
  proksimuman 10-ms plenumtempon. Mallonga laboro inter interrompoj povas
  ricevi nul specimenojn; ne estas sub-tika precizeco aŭ apartigo inter
  uzantreĝima kaj kernreĝima laboro de la sama fadeno. Periodoj perditaj dum
  malŝaltitaj interrompoj ne estas rekonstruitaj. La sumkontrolo validas
  antaŭ saturiĝo aŭ horloĝa superfluo, ne kiel senfina tempa garantio.

**Lokaj kontroloj (2026-11-16).** `just kontroli`, `just iso` kaj `just iso-arm`
sukcesis. La kvar QEMU-vojoj atingis la finan staton kun 6 mortintaj,
0 pretaj kaj 0 blokitaj fadenoj, sen `MALBONE`; la SMAP/PAN-provoj atingis
la atenditajn protektajn esceptojn. La 100-ms dormo revenis post 10 tikoj,
`maks_vekprokrasto=0`, kaj la antaŭokupa provo plu observis 4/8/16/4 tikojn.

| Vojo | Sumo / horloĝo | Laboraj specimenoj | Ripozaj specimenoj |
| --- | --- | --- | --- |
| `x86_64` PVH | 1000 / 1000 | 64 | 936 |
| `x86_64` BIOS-ISO | 1000 / 1000 | 68 | 932 |
| `arm64` Image | 1000 / 1000 | 73 | 927 |
| `arm64` UEFI-ISO | 1000 / 1000 | 75 | 925 |

La mezuroj venas de la ripetita loka kontrolo post la pruva riparo (2026-11-16);
ili anstataŭas la unuajn valorojn de la sama tago. La malsamaj distribuoj estas
realaj observaĵoj de apartaj praŝarĝoj, ne postulo de bit-identa tempo inter
arkitekturoj. La tri lokaj kontadaj provoj sukcesis: tempopecoj donas 2/4/8
specimenojn dum 14 tikoj; ripetaj cedoj ŝanĝas elekton sed ne la specimenaron;
ripozo, blokita stato, veko kaj morto konservas la ĝustan atribuon en fiksa
scenaro.

**Malsukcesa DI #8 kaj riparo (2026-11-16).** La unua Fazo 3-puŝo
(`f0781f5`) trafis ruĝan `kani-kontroli`: `tempopecoj_konservas_plenumtikojn`,
`cedo_ne_kreas_tempon` kaj `ripozo_kaj_blokado_apartigas_tempon` malsukcesis
ĉe `memcmp.unwind.0`. La tuta-tabela egaleco de naŭ `u64`-oj malvolviĝis al
72-bajta `memcmp`, kiu postulis pli ol la fiksitaj 12 aŭ 16 malvolvaj paŝoj;
la kvara, simbola pruvo sukcesis. La antaŭa konkludo, ke la videblaj
Rust-bukloj difinas la malvolvan bezonon, estis troa: la kompilo aldonas sian
propran bajtan buklon.

Aldone `vekotemporizilo::kani_proofs::reenmeto_kaj_forigo` estis nuligita de la
600-sekunda `timeout`: la unua voko de la solvilo daŭris 532 sekundojn kaj la dua
ne finiĝis antaŭ la limo. En la antaŭa verda DI la sama pruvo bezonis proksimume
9 minutojn kaj 31 sekundojn, do temas pri randa plenumtempo, ne pri nova
kontraŭekzemplo; en tiu antaŭa DI ĉiuj asertoj estis verdaj.

Por ne lasi ruĝan `main`, `f0781f5` estis malfarita per la nemaliga reverta
komit `1407460`, kiu revenigis la validigitan Fazon 2 (`0.6.1`) al la deponejo.
Poste la Fazo 3-ŝanĝoj estis reaplikitaj loke kaj la tri egalecoj anstataŭitaj
per la helpa `samaj_plenumtikoj`, kiu komparas naŭ erojn per skalaraj komparoj.
Ĉiuj asertoj, la naŭ kontadaj eroj (inkluzive nuloj) kaj la malvolvaj kontroloj
restas; neniu kontrolo estis malŝaltita aŭ malstreĉita.

**Formala pordego — verda (DI #10).** La riparita Fazo 3 estis puŝita kiel
`70e1e3e`; DI #10 (rulo 43843897740) finiĝis sukcese: 43 el 43 laboroj kaj 41
Kani-pruvoj, de 2026-11-16 09:53:51Z ĝis 10:02:52Z (9 min 1 s). La kvar novaj
pruvoj en `kani_plenumtempo` sukcesis:
`tempopecoj_konservas_plenumtikojn`, `cedo_ne_kreas_tempon`,
`ripozo_kaj_blokado_apartigas_tempon` kaj
`nur_la_nuna_nombrigilo_ŝanĝiĝas_kaj_saturiĝas`. La unuaj tri reuzas la
fiksajn lokajn scenarojn; la lasta kontrolas arbitran nunan identigilon kaj
arbitrajn `u64`-nombrilojn por atribuo kaj saturiĝo de unu specimeno. La
bloka/morta scenaro rekte modelas statŝanĝojn, ne la tutajn kuntekstŝaltajn
vojojn. La kupa pruvo `vekotemporizilo::kani_proofs::reenmeto_kaj_forigo`,
kiu en DI #8 trafis la templimon, sukcesis ĉi-foje en 7 min 48 s. Kani ne estis
rulita loke; la DI-matrico eltrovis ĉiujn pruvojn aŭtomate. La formala pordego
de M16 Fazo 3 estas verda.

**Versio.** 0.6.2 (Fazo 3).

**Fermo (2026-11-21).** La tri fazoj plenumis la akceptkriteriojn. La
«eventuala SMP-esploro kun IPI» estis forigita el la celo de 1.0: la kerno estas
unuprocesora kaj protektas la kritikajn sekciojn per malŝaltitaj interrompoj, do
SMP postulus apartajn ŝlosilojn, po-CPU-staton kaj IPI-infrastrukturon. La laboro
restas en la vojmapo kiel M21, post 1.0.

---

### M17 — Konservado, dosiersistemo kaj ŝelo

**Celo.** Transformi MiKerno-n el nura demonstracio al uzebla sistemo per aldono de daŭra konservado, dosierujaj operacioj kaj uzant-interaga ŝelo.

**Taskoj.** `virtio-blk`-pelilo, simpla nurlega dosiersistemo (SNDS), uzantspaca kupa alokilo, ELF-ŝargo el dosiero (`exec`), kaj ŝelo kun la devigaj Esperantaj komandnomoj (`eldiri`, `listi`, `legi`, `procezoj`, `mortigi`, `ruli`).

#### 1. Fazoj de Efektivigo

##### Fazo 1: `virtio-blk` pelilo kaj PCI-bazo (Versio 0.7.0)
*   **Enhavo**:
    *   Minimuma PCI-konfigura spaca legilo (nur por QEMU).
    *   `virtio` moderna interfaco (MMIO por `arm64`, PCI por `x86_64`).
    *   Virtio-vicoj (Virtqueues) kun DMA-bazitaj priskribiloj.
    *   Bloka legi/skribi-interfaco en la kerno (`kerno/konservado/virtio_blk.rs`).
*   **Decidoj**:
    *   C17.1: Ni subtenas nur `virtio-blk` por QEMU; reala SATA/NVMe restas por post 1.0.
    *   C17.2: DMA-bufruj estas alokitaj en la kerna spaco kaj mapitaj al la aparato; ni uzas `UnsafeCell` kun striktaj `core::sync::atomic` bariloj.

##### Fazo 2: Simpl NurLega Dosiersistemo - SNDS (Versio 0.7.1)
*   **Enhavo**:
    *   Propra, ekstreme simpla nurlega dosiersistemo (`SimplaDosiersistemo`).
    *   Strukturo: Superbloko, Inoda tabelo, Dosierujaj eroj (nomo + inoda indekso), Datumblokoj.
    *   Ilo `tools/krei_snds_img.sh` por paki dosierujon en `mikerno.snds` dum konstruo.
    *   Kerna interfaco: `malfermi`, `legi`, `listi_dosierujon`.
*   **Decidoj**:
    *   C17.3: Ni evitas FAT12/16 pro ĝia komplekseco kaj bajtordaj problemoj. SNDS estas grandendiana aŭ etendiana laŭ la gastiganto (defaŭlte etendiana).
    *   C17.4: Maksimuma dosierlongo estas 64 KiB por eviti komplikajn nekontiguajn blokojn en ĉi tiu fazo.

##### Fazo 3: Uzantspaca kupo kaj `exec` (Versio 0.7.2)
*   **Enhavo**:
    *   Nova sistemvoko `SYS_BRK` (13) por etendi la uzantan datumsegmenton.
    *   Simpla `bump` aŭ `free-list` kupa alokilo en `horizonto/src/biblioteko.rs`.
    *   Nova sistemvoko `SYS_EXEC` (14): legas ELF-dosieron el SNDS, validigas ĝin, kreas novan adresan spacon, kaj lanĉas ĝin en Ring 3.
*   **Decidoj**:
    *   C17.5: `SYS_EXEC` anstataŭigas la nunan procezon (kiel `execve`), ne kreas novan (kiel `fork`). `fork` restas kiel teknika ŝuldo.
    *   C17.6: La ŝelo uzas `SYS_BRK` por allokigi bufrujn por enigaj linioj.

##### Fazo 4: Ŝelo kaj bazaj komandoj (Versio 0.7.3)
*   **Enhavo**:
    *   La `horizonto` bildo fariĝas plena ŝelo (`horizonto/src/ligo.rs`).
    *   La prompto de la objekta ŝelo estas `ligo:~>`; ĝi sekvas la filozofion de PowerShell 7: la fluo portas objektojn/rekordojn, ne tekston, kaj `listi` montras koloran tabelon laŭ la ĵetonoj de FluoU.
    *   Lega bufrujo el COM1 (seria konzolo) aŭ frambuffera klavaro (se havebla).
    *   Komandoj:
        *   `eldiri <teksto>`: presas al la konzolo.
        *   `listi [dosierujo]`: listigas dosierojn en SNDS.
        *   `legi <dosiero>`: legas kaj presas dosieran enhavon.
        *   `procezoj`: montras la procezan tabelon (`SYS_PROCEZOJ`).
        *   `mortigi <id>`: mortigas procezon per `SYS_MORTIGI`; `pid ≤ 1` estas protektita.
        *   `ruli <dosiero>`: kreas novan procezon el SNDS (`SYS_LANĜI`).
*   **Decidoj**:
    *   C17.7: La maksimuma SNDS-dosiero altiĝas de 64 KiB al 128 KiB. La ŝelo
        kaj ĝia helpteksto ne plu eniras la malnovan limon; la bildo aŭtomate
        kreskas al 256 sektoroj (128 KiB) kaj la memprovo restas valida.
    *   C17.8: `ruli` kreas novan procezon per aparta `SYS_LANĜI` (20), ne
        anstataŭigas la ŝelon per `SYS_EXEC`; tiel la ŝelo pluvivas la lanĉon
        kaj `mortigi` povas fermi la novan procezon. `SYS_EXEC` restas por la
        bildoj, kiuj mem transprenas la procezon.

##### Fazo 5: Arkitektura adaptado kaj purigo (Versio 0.7.4)
*   **Enhavo**:
    *   Certigi, ke `virtio-blk` MMIO-vojo funkcias sur `arm64` (QEMU `virt`).
    *   Ĝisdatigi `just kontroli` kaj DI por inkluzivi la novajn komandojn.
    *   Forigi provizorajn `#[allow]`-ojn aldonitajn dum M17.

#### 1a. Fazo 1 — efektivigita (0.7.0)

**Transporta tavolo.** `arkitekturo/komuna.rs` difinas `VirtioTransporto`,
`VirtioSpeco` kaj la modernajn (virtio 1.0) registrajn alirojn: trajtoj, vico,
priskribilaj adresoj, sciigo kaj kapacito. Sur `x86_64` la aparato troviĝas per
la PCI-konfigura spaco (`pci.rs`); la modernaj kapabloj (`common`, `notify`,
`device`) estas legataj el la kapablolisto, la BAR-oj mapiĝas nekaŝeble, kaj la
buso/memoro-mastroj ŝaltiĝas. Sur `arm64` la MMIO-fenestro
`0x0a000000..0x0a004000` estas mapita nekaŝeble kaj la unua moderna
`virtio-blk` (`magio=0x74726976`, versio 2, aparato 2, vendor QEMU) elektiĝas.
QEMU bezonas `-global virtio-mmio.force-legacy=false`, alie la MMIO-aparato
restas en la malnova (versio 1) formato.

**Pelilo.** `mikerno/src/konservado/virtio_blk.rs` interkonsentas nur
`VIRTIO_F_VERSION_1`; aliaj trajtoj estas rifuzataj per malplena
`driver_features`. Unu vico de ok priskribiloj uziĝas por la petoj. La vico,
la disponebla ringo, la uzita ringo kaj la petbufro (16-bajta `BlkKapo`,
1-bajta stato, 512-bajta datumoj) loĝas en kvar sinsekvaj kadroj el
`KadraAlokilo`; la aparato atingas ilin per la identeca mapo. Antaŭ la sciigo
kaj antaŭ ĉiu legado de la uzita ringo staras `fence(Ordering::SeqCst)`.
`Vico` mem tenas la sekvan disponeblan indekson kaj la lastan uzitan indekson;
ĉiu peto atendas la uzitan ringon per polusa buklo (sen interrompoj).

**Kerna interfaco kaj memprovo.** `legi_blokon`, `skribi_blokon` kaj `kapacito` estas
la publika surfaco; la pelilo komenciĝas post la temporizilo. La memprovo legas
la unuajn 64 sektorojn, kalkulas FNV-1a-haketon, skribas determinisman ŝablonon
en la lastan sektoron, relegas ĝin, kaj restarigas la originalon. En Fazo 1 la
diskon (64 sektoroj po 512 bajtoj) kreis `tools/krei-testan-diskon.sh`; ekde
Fazo 2 la sama memprovo ruliĝas sur la SNDS-bildo (128 sektoroj). Ambaŭ
QEMU-scripts aldonas `-drive`/`-device` kaj `-snapshot`, do la memprovo ne
ŝanĝas la dosieron.

**Lokaj rezultoj (2026-11-16, versio 0.7.0).**

| Vojo | Transporto | Linio |
| --- | --- | --- |
| x86_64 PVH | PCI | `[konservado] virtio-blk: 64 sektoroj legitaj, haketo 0xc139f0538c943325` |
| x86_64 BIOS-ISO | PCI | sama haketo; `skribo kaj restarigo (bone)` |
| arm64 Image | MMIO | sama haketo; `skribo kaj restarigo (bone)` |
| arm64 UEFI-ISO | MMIO | sama haketo; `skribo kaj restarigo (bone)` |

**Riparitaj kaŭzoj dum la unua efektivigo.** La PCI-kapablolisto ne estas
sinsekva (0x98 → 0x84 → 0x70 …), do la serĉo ne rajtas postuli kreskantan
montrilon. La disponebla indekso devas progresi post ĉiu peto; alie la aparato
vidas nur la unuan peton. La MMIO-statuso estas 32-bita registro: bajta
legado/skribado ne atingas la aparaton, do la trajta interkonsento ŝajne
malsukcesas. Ĉiuj tri estis riparitaj kaj la kvar vojoj estas verdaj.

**Nuba DI (2026-11-16).** Runo
[#43886335925](https://github.com/makoto-lernanto/mikerno/actions/runs/43886335925)
ĉe `0e5b627`: ĉiuj 43 taskoj verdaj — `kontroli-kaj-konstrui` (19 s, inkluzive
`just konstrui-arm` por la plata arm64-`Image`), `kani-pretigi` (53 s) kaj 41
pruvoj de la matrico `kani-kontroli`; la tuta runo daŭris 11 min 45 s. La
arm64-bildo do estas ankaŭ ligata kaj konvertata en DI, ne nur lintata.

**Eldono.** [`v0.7.0`](https://github.com/makoto-lernanto/mikerno/releases/tag/v0.7.0)
enhavas `mikerno.iso` (SHA-256
`4afacbc00239d7b9127cdb2b8086ba66ce1d961722f7493281e96f8fc00e0897`) kaj
`mikerno-arm.iso` (SHA-256
`af405daa3aa573315902382c2fe30d744cd3fbc541a26dc9b858cc8c1c364de4`).

**Limigoj.** Nur modernaj transportoj, nur QEMU, polusa atendo, unu vico, po
unu sektoro per peto, sen IOMMU (M20) kaj sen interrompoj por la fino de DMA.

**Versio.** 0.7.0 (Fazo 1).

#### 1b. Fazo 2 — efektivigita (0.7.1)

**Bildo.** SNDS uzas 512-bajtajn sektorojn kaj etendianajn kampojn. La
superbloko en sektoro 0 portas la magion `SNDS`, version 1, la sektoran kaj
inodan grandojn, la nombron da inodoj, la inodan tabelon, la unuan datuman
sektoron, la kapaciton kaj la radikan inodon. Inodo (16 bajtoj) enhavas la
tipon (dosiero aŭ dosierujo), la grandon, la unuan sektoron kaj la nombron da
sektoroj. Dosieruja ero (64 bajtoj) konsistas el 4-bajta inoda indekso kaj
60-bajta nomo kun fina NUL; nomoj do havas maksimume 59 bajtojn. Dosiero estas
kontigua ene de sia inodo, kaj la maksimuma grando estas 64 KiB (C17.4). La
bildo havas almenaŭ 128 sektorojn.

**Pakilo.** `tools/krei_snds_img.sh` legas dosierujon (defaŭlte
`mikerno/snds/`) kaj skribas `target/mikerno.snds`; `just snds` faras la samon
sen QEMU. La skripto estas unu `python3`-programo en la ŝelo: ĝi ordigas la
erojn laŭ UTF-8-bajtoj, rifuzas nomojn pli longajn ol 59 bajtoj, dosierojn pli
grandajn ol 64 KiB kaj ne-regulajn dosierojn, kaj plenigas la reston per nuloj.
Du ruloj produktas identan bildon (SHA-256
`36a7ebd9cc08d2a729025fb285810ea85ec9ec2feac366f041be824f638d4e52`).

**Kerna interfaco.** `konservado/snds.rs` validigas la superblokon kaj ĉiun inodon
(limoj, sektornombro, tipo) antaŭ ol uzi ĝin. `SimplaDosiersistemo` tenas la
superblokon post la muntado; `malfermi(vojo)` solvas relativan vojon ekde la
radika inodo, `legi(dosiero, bufro)` postulas sufiĉe grandan bufron kaj legas
la tutan dosieron, kaj `listi_dosierujon(vojo, vizito)` donas la erojn al
kromprogramo. La legadoj uzas la saman `virtio-blk`-pelilon; ne ekzistas
sektora kaŝmemoro, ĉiu aliro legas la aparaton. La dosiersistemo estas nurlega
kaj ne havas apartan VFS-tavolon; `exec` uzos ĝin en Fazo 3.

**Memprovo.** Post la muntado la kerno kalkulas FNV-1a-haketon super la nomoj,
la grandoj kaj la enhavoj de ĉiuj dosieroj, presas la nombrojn kaj la haketon,
legas `bonveno.txt` kaj komparas ĝin kun la atendata teksto, kaj listigas
`notoj`. La muntado okazas tuj post la `virtio-blk`-memprovo; se ĝi
malsukcesas, la kerno presas `[dosiersistemo] SNDS (MALBONE): …` kaj daŭrigas
la ceterajn scenarojn.

**Lokaj rezultoj (2026-11-18, versio 0.7.1).**

| Vojo | Linio |
| --- | --- |
| x86_64 PVH | `[konservado] virtio-blk: 64 sektoroj legitaj, haketo 0x840ee03e1d84f800`; `[dosiersistemo] SNDS: 4 dosieroj, 1 dosierujo. Haketo: 0x3ba743bb3a5561c3` |
| x86_64 BIOS-ISO | sama duopo; `[dosiersistemo] legado (bone): bonveno.txt, 18 bajtoj` |
| arm64 Image | sama duopo; `[dosiersistemo] listado de notoj: dua.txt, unua.txt` |
| arm64 UEFI-ISO | sama duopo; la kvar vojoj estas verdaj |

**Nuba DI (2026-11-18).** Runo
[#44246263834](https://github.com/makoto-lernanto/mikerno/actions/runs/44246263834)
ĉe `cbfca8b`: ĉiuj 43 taskoj verdaj — `kontroli-kaj-konstrui` (23 s, inkluzive
`just konstrui-arm` por la plata arm64-`Image`), `kani-pretigi` (49 s) kaj 41
pruvoj de la matrico `kani-kontroli`; la tuta runo daŭris 11 min 9 s. La solaj
anoncoj estis ĝeneralaj avertoj pri Node.js 20, kiuj ne rilatas la kodon.
La SNDS-memprovo ne havas propran Kani-pruvon; ĝi ruliĝas en la startoj, dum
la formala pordego restas la ekzistanta matrico.

**Eldono.** [`v0.7.1`](https://github.com/makoto-lernanto/mikerno/releases/tag/v0.7.1)
(etikedo ĉe `cbfca8b`) enhavas `mikerno.iso` (SHA-256
`8ce4d37bdbb8ed9c1a7289b5e3c61aa992e58ddfc4f99783162a50a5b0e915ad`) kaj
`mikerno-arm.iso` (SHA-256
`32f87672070866eb684e5ffe0c7987fec62c4d88f7095ddfa60d4e835ccf6bbd`). La du
ISO-oj estis rekonstruitaj el la puŝita kodo `7dc09b0` (esperantigo de la
terminaro) post la verda DI-runo
[#44319290324](https://github.com/makoto-lernanto/mikerno/actions/runs/44319290324),
kaj praŝarĝitaj; la dekstraj elŝutaj ligiloj de la retejo montras al ĉi tiu
etikedo.

**Limigoj.** Nurlega; unu ebeno da dosierujoj sen aparta VFS; dosiero estas
kontigua ene de sia inodo; neniu kaŝmemoro; la bildo estas fiksita dum
konstruo (ĝisdatigo postulas novan bildon); maksimuma dosiero 64 KiB (C17.4).

**Versio.** 0.7.1 (Fazo 2).

#### 1c. Fazo 3 — efektivigita (0.7.2)

**Adresaro.** La uzanta bildo restas ĉe `0x1_0000_0000`, la stako okupas la
tutan `0x1000_0000`–`0x1010_0000` (16 MiB), kaj la kupo komenciĝas tuj poste:
`UZANTA_KUPO_BAZO = 0x1_0200_0000`, kun limo `UZANTA_KUPO_FINO =
0x2_0000_0000`. La sekretaj paĝoj ĉe `0x2_0000_0000` do restas ekster la kupo.

**`SYS_BRK` (13).** `Procezo` ricevas la kampon `kupo_fino` (komenca valoro
`UZANTA_KUPO_BAZO`) kaj la metodojn `kupaj_limoj()` kaj `etendi_kupon(nova,
alokilo)`. La semantiko sekvas `brk`: `nova == 0` redonas la nunan limon; peto
en `[UZANTA_KUPO_BAZO, UZANTA_KUPO_FINO]` mapas la mankantajn paĝojn kiel
nuligitajn `UZANTA_DATUMOJ`-foliojn kaj redonas la novan limon; peto ekster la
intervalo aŭ mapada eraro redonas la malnovan limon. La limo neniam
malpliiĝas: `nova` malpli alta ol la nuna valoro nur redonas la nunan limon,
do `brk` estas monotona kaj nenia malmapo okazas. La voko validas nur el Ring 3
kaj ruliĝas sub `InterrompaGardo`.

**Kupa alokilo.** `horizonto/src/biblioteko.rs` uzas simplan `bump`-alokilon:
`KUPO_NUNA` kaj `KUPO_FINO` estas atomaj `usize`-oj; la unua `aloki` vokas
`brk(0)` por lerni la bazon, poste `brk`-as la aliniitan finon (`KUPO_ALINIO =
16`) antaŭ ol redoni la montrilon. `liberigi` estas malplena — la kupo kreskas
nur. La buklo en `horizonto` alokas 4096 bajtojn, skribas kaj relegas ŝablonon
(mod 251) kaj presas la akceptan linion.

**`SYS_EXEC` (14).** `kerno/exec.rs` legas la vojon (1–255 bajtoj) el la uzanta
spaco sub `StacGardo`, postulas validan UTF-8-on sen NUL, malfermas la dosieron
per SNDS, postulas almenaŭ 64-bajtan ELF-kapon, alokas kontiguajn kadrojn per
`aloki_kontiguajn`, legas la dosieron rekte en ilin kaj muntas ĝin per
`munti_el_bufro` (la sama `ŝargi_bildon` kiel la praŝarĝa vojo) en novan
`Spaco`-n kun freŝa stako. `Procezo::anstataŭigi_spacon` ŝaltas la kernan
radikon se la malnova spaco estas aktiva, anstataŭigas la spacon, restarigas
`kupo_fino` kaj detruas la malnovan spacon; poste `procezo::aktivigi(id)` kaj
`eniri_uzanton(..., REĜIMO_EXEC, id)`. La eniro neniam revenas; malsukceso
presas `[kerno] exec: procezo N malsukcesis: …` kaj la voko redonas
`MALĜUSTA_ARG`. `libmikerno::starto::REĜIMO_EXEC` (4) igas la novan bildon
raporti `[ring3] exec: nova bildo funkcias (procezo N)` anstataŭe ripeti la
testojn (C17.5: `exec` anstataŭigas la nunan procezon; `fork` restas ŝuldo).

**arm64-aliniiĝo.** La arm64-ELF estis 90 520 bajtoj pro la defaŭlta 64 KiB
`max-page-size` de `rust-lld`; `horizonto/build.rs` nun pasigas `-z
max-page-size=4096`, do la segmentoj ne plu havas 64 KiB-truojn kaj la bildo
(31 056 bajtoj) taŭgas por la 64 KiB-limigo de SNDS (C17.4).

**SNDS-aldonaĵoj.** `tools/krei_snds_img.sh` akceptas pliajn argumentojn
`nomo=vojo`, kiujn ĝi metas en la radikon de bildo kopiita al provizora
dosierujo. `tools/run-qemu.sh` kaj `tools/run-qemu-arm.sh` aldonas
`horizonto.elf=<konstruita horizonto>`; tiel la sama bildo servas kiel celo de
`SYS_EXEC` en ambaŭ arkitekturoj.

**Lokaj rezultoj (2026-11-19, versio 0.7.2).**

| Vojo | Linio |
| --- | --- |
| x86_64 PVH | `[ring3] kupo: alokita 4096 bajtoj ĉe 0x102000000`; `[kerno] exec: procezo 5 anstataŭigita per horizonto.elf (39648 bajtoj, enirpunkto 0x100002140)`; `[ring3] exec: nova bildo funkcias (procezo 5)`; `[memoro] izolado (bone): 64771 kadroj antaŭ, 64771 post` |
| arm64 Image | `[ring3] kupo: alokita 4096 bajtoj ĉe 0x102000000`; `[kerno] exec: procezo 5 anstataŭigita per horizonto.elf (31056 bajtoj, enirpunkto 0x100000728)`; `[ring3] exec: nova bildo funkcias (procezo 5)`; `[memoro] izolado (bone): 63979 kadroj antaŭ, 63979 post` |

Ambaŭ vojoj finiĝas per `[kerno] fina stato: 6 mortintaj, 0 pretaj, 0
blokitaj` kaj nul `MALBONE`-linioj; la pluraj `[eraro] procezo …`-linioj estas
la intencaj negativaj provoj (montrilo, sekreta paĝo, kapablo, `SMAP`).

**Nuba DI (2026-11-19).** Runo
[#44469170723](https://github.com/makoto-lernanto/mikerno/actions/runs/44469170723)
ĉe `b6b7549`: ĉiuj 43 taskoj verdaj — `kontroli-kaj-konstrui`, `kani-pretigi`
kaj la 41 pruvoj de la matrico `kani-kontroli`; la runo daŭris 11 min 15 s.

**Eldono.** [`v0.7.2`](https://github.com/makoto-lernanto/mikerno/releases/tag/v0.7.2)
(etikedo ĉe `b6b7549`) enhavas `mikerno.iso` (SHA-256
`4dd10e84b3b160d2e01344a3fabfab2047da7d1aea3ab263298c64b83edf8ac4`) kaj
`mikerno-arm.iso` (SHA-256
`b739892d259d9d035b22af19609b02b0b7ed299d9ee94e467e098eabdf435ea2`). La du
ISO-oj estis rekonstruitaj el la puŝita kodo post la verda DI-runo kaj
praŝarĝitaj antaŭ la alŝuto; la retejo montras la version 0.7.2 kaj la
elŝutajn ligilojn al ĉi tiu etikedo.

**Limigoj.** `brk` nur pligrandigas kaj neniam malmapas; la alokilo ne
liberigas; `exec` anstataŭigas la procezon (neniu `fork`); la celata dosiero
devas esti en la radiko de SNDS kaj havi maksimume 128 KiB (64 KiB en 0.7.2;
la limo altiĝis en la Fazo 4, vidu C17.7); la bildo de
`horizonto` devas esti pakita en la SNDS-bildon dum la konstruo.

**Versio.** 0.7.2 (Fazo 3).

#### 1d. Fazo 4 — efektivigita (0.7.3)

**Objekta ŝelo Ligo.** `horizonto/src/ligo.rs` anstataŭas la memprovajn
reĝimojn de la bildo per vera ŝelo. `libmikerno::starto::REĜIMO_ŜELO` (6) kaj
`REĜIMO_FONO` (5) distingas la du procezojn, kiujn la kerno kreas post la
izolada scenaro: procezo 1 «ŝelo» eniras `ligo::starti()`, procezo 2 «fono»
restas en `dormi(1000)`-buklo. La ŝelo legas bajtojn per `SYS_ENIGI` (15), ne
eĥas la enigon loke kaj reskribas la linion per `\r\x1b[K` plus la
prompto; la ekrana prezento de la frambufo konsumas la samajn `ANSI`-sekvencojn
kiel la seria konzolo.

**Objektoj, ne teksto.** La dukto transdonas `Vico`-n da `Rekordo`-j
(`Dosierero` el `libmikerno::registro`, 72 bajtoj, kaj `ProcezoRekordo`, 104
bajtoj). La unua stadio produktas rekordojn (`listi`, `legi`, `procezoj`,
`eldiri`, `pri`), kaj la sekvaj stadioj konservas la kampan strukturon:
`filtri` komparas nombrojn laŭ la montrata unuo, `ordigi` ordigas laŭ kampo,
`unua` tranĉas, `sumi` kaj `nombri` produktas skalaron, `montri` projekcias
kolumnojn, `teksto` estas la eksplicita teksta limo. `Speco` difinas la
kampojn de ĉiu familio: dosiero (`nomo`, `tipo`, `grandeco`, `tenilo`),
procezo (`pid`, `nomo`, `stato`, `memoro`, `permesoj`), mesaĝo (`noto`) kaj
kampo (`kampo`, `valoro`). La ŝelo ne konvertas la fluon al teksto antaŭ la
fina stadio.

**Koloroj laŭ FluoU.** La tabelo uzas la ĵetonojn de `docs/FLUOU.md` §2:
kapo en `FG_TEKSTO3`, nomoj en `FG_NOMO`, nombroj dekstre alĝustigitaj,
statoj en `FG_SUKCESO`/`FG_INFORMO`/`FG_DANĜERO`, kaj la tenila valoro en
`FG_ORO` sur `BG_TENILO` — ĉiam kune kun la teksto `TENILO`, do la koloro
neniam estas la sola portanto de informo. `temo` kaj `akcento` elektas la
koloraron; `akcento` akceptas la ses akcentojn de FluoU.

**Komandoj.** `helpu`, `listi`, `legi`, `procezoj`, `mortigi`, `ruli`,
`eldiri`, `pri`, `temo`, `akcento`, `eniro`, `filtri`, `ordigi`, `unua`,
`sumi`, `nombri`, `montri`, `teksto`, `purigi` kaj `fini`. `mortigi`
protektas nur `pid ≤ 1`; la kerno mem rifuzas `0` kaj `1` per `NEPERMITITA`
(-13). `ruli` vokas `SYS_LANĜI` (20), kiu kreas novan procezon el SNDS
(la nova krado `saluto` presas `[saluto] saluton el la procezo N; ĝis
revido`). `fini` (aŭ `Ctrl+D` en malplena linio) finas la ŝelon per
`SYS_FINI`.

**Eniga redaktado.** La ŝelo havas historian ringon (8 eroj, supre/malsupre
per la sagoklavoj), `Tab`-kompletigon de la unua vorto kaj de la komandaro
(komuna prefikso aŭ lista propono), `Ctrl+C` por malplenigi la linion,
`Ctrl+L`/`purigi` por malplenigi la ekranon. La kerna eniga bufro estas la
UART-FIFO; la ŝelo do legas unu bajton post alia kaj mem konservas la linion.

**SNDS-limo kaj bilda grando (C17.7).** La ŝelo kun sia helpo superis la
malnovan 64 KiB-limon. `mikerno/src/konservado/snds.rs` kaj
`tools/krei_snds_img.sh` nun akceptas 128 KiB; la bildo kreskas al 256
sektoroj kaj la virtio-blk-memprovo restas valida. Por teni la bildojn
malgrandaj, `Cargo.toml` donas al `horizonto` kaj `saluto` `opt-level = "z"`,
`codegen-units = 1` kaj tutan `strip`; la rezulto: `horizonto` 97 048 bajtoj
(x86_64) kaj 93 816 bajtoj (arm64), `saluto` 16 024 kaj 16 664 bajtoj.

**Perdita vekigo en `hlt`/`wfi`.** La atenda buklo de la kerno post la ŝelo
ŝajne ne rimarkis la malaperon de procezo 1. La kaŭzo estis `options(nomem)`
ĉe la `hlt`/`wfi` inline-asm: ĝi diris al la kompililo, ke la instrukcio ne
legas memoraĵon, do la kompililo rajtis eltiri la legadon de la proceza
tabelo el la buklo. Sen `nomem` la legado restas en la buklo kaj la
interrompa traktilo videblas al la kompililo. Ĉi tiu latenta cimo koncernis
ankaŭ la antaŭajn atendojn de tikoj.

**Riparo post la unua eldono.** La unue alŝutita 0.7.3-bildo ankoraŭ
enhavis malnovan diagnozan eligon en la temporizila traktilo: ambaŭ arkoj
skribis `[horloĝo] tiko N` dum la unuaj kvin tikoj kaj poste ĉiun 100-an
tikon (≈1 s) al la seria konzolo dum la tuta funkciado. Ĝi intermiksiĝis kun
la `ligo:~>`-prompto kaj eĉ kun la vicoj de `listi`. La eldono estis
retirita: la du ISO-oj kaj la etikedo `v0.7.3` estis forigitaj, `main` estis
restarigita al la antaŭa stato, kaj la eligaj linioj estis forigitaj el
`x86_64/temporizilo.rs` kaj `arm64/temporizilo.rs`; la tika nombrilo kaj la
planista voko restas senŝanĝaj. Novaj lokalaj provoj (x86_64 PVH kaj arm64
Image) montris nulan `[horloĝo]`-eligon dum plursekundaj paŭzoj ĉe la
prompto, kaj la ŝelo plu funkcias. La du riparoj estas la kommitoj
`4abd527` (temporizila eligo) kaj `d66e694` (puraj ASCII-nomoj); la nova
eldono estas kreita el la dua komito.

**Puraj ASCII-komandnomoj.** Laŭ la lingva regulo, ĉiuj Ligo-komandnomoj
kaj argumentoj estas Esperantaj vortoj, kiuj jam estas puraj ASCII: la
komando `lanĉi` fariĝis `ruli`, la mesaĝa kampo `mesaĝo` fariĝis `noto`, kaj
la akcento `ĉielo` fariĝis `lazuro` (helblua). La helpo, la eraroj, la
tabelaj kapoj kaj la normaj dokumentoj sekvas la samajn nomojn; la x-sistemo
restas malpermesita.

**Lokaj rezultoj (2026-11-19, versio 0.7.3).**

| Vojo | Linio |
| --- | --- |
| x86_64 PVH | `[kerno] ŝelo startas kiel procezo 1; por fini: fini`; `listi` -> `bonveno.txt 18 B TENILO 0x0001`, `horizonto.elf 94,7 KiB`, `legu.txt 158 B`, `notoj dosierujo 128 B`, `saluto.elf 15,6 KiB`; `listi \| sumi grandeco` -> `SUMO DE GRANDECO 110,7 KiB`; `procezoj` -> `1 ŝelo Kuranta`, `2 fono Preta`; `mortigi 2` -> `[procezo] 2 detruita: 1 privataj PDPT-oj, PML4 0x261000, 45 kadroj liberigitaj` kaj `Procezo 2 (fono) finiĝis.`; `ruli saluto.elf` -> `[kerno] nova procezo 3 lanĉita el SNDS: saluto.elf (enirpunkto 0x100000c31)`, `Procezo 3 lanĉita: saluto.elf` kaj `[saluto] saluton el la procezo 3; ĝis revido`; `fini` -> `[kerno] ŝelo finiĝis; la kerno daŭras`; `[kerno] fina stato: 7 mortintaj, 0 pretaj, 0 blokitaj; 2710 tikoj` |
| arm64 Image | la sama interagado per PL011; `listi` montras `18 B`, `91,7 KiB` kaj `128 B`, `sumi grandeco` -> `SUMO DE GRANDECO 108,2 KiB`; `mortigi 2` -> `[procezo] 2 detruita: 9 privataj subtabeloj, TTBR0 0x4053c000, 43 kadroj liberigitaj` kaj `Procezo 2 (fono) finiĝis.`; `ruli saluto.elf` -> `[kerno] nova procezo 3 lanĉita el SNDS: saluto.elf (enirpunkto 0x100000028)`; `[kerno] fina stato: 7 mortintaj, 0 pretaj, 0 blokitaj; 2840 tikoj` |

Ambaŭ vojoj havas nul `MALBONE`-liniojn; la ŝelo kaj la fono malaperas antaŭ
la fina stato, do la kadra bilanco restas pura. La nesukcesaj komandoj
ellasas la Esperantajn erarojn kun la kodo kaj ne haltigas la ŝelon: `ls` ->
`Nekonata komando: «ls» (-2) — tajpu helpu`, `legi neniu.txt` ->
`✕ legi: dosiero ne ekzistas: neniu.txt (-3)`, `mortigi 1` ->
`procezo 1 estas protekta sistema procezo (-1)`.

**Nuba DI (2026-11-19).** Runo
[#44559431844](https://github.com/makoto-lernanto/mikerno/actions/runs/44559431844)
ĉe `d66e694`: ĉiuj 43 taskoj verdaj — `kontroli-kaj-konstrui`, `kani-pretigi`
kaj la 41 pruvoj de la matrico `kani-kontroli`; la runo daŭris 11 min 10 s.

**Eldono.** [`v0.7.3`](https://github.com/makoto-lernanto/mikerno/releases/tag/v0.7.3)
(etikedo ĉe `d66e694`) enhavas `mikerno.iso` (SHA-256
`f1bde04e71a260b87edb998f2901e05800d95b37a6cc93b0bd1b8bba1725daa8`) kaj
`mikerno-arm.iso` (SHA-256
`e3af18f500e2db7684ffe993c4de85d190b0773b7681bd68129ec0358140a53b`). La du
ISO-oj estis konstruitaj el la puŝita kodo post la verda DI-runo kaj
praŝarĝitaj antaŭ la alŝuto; la retejo montras la version 0.7.3 kaj la
elŝutajn ligilojn al ĉi tiu etikedo.

**Limigoj.** SNDS restas nurlega; la ŝelo legas COM1 per polusa `SYS_ENIGI`
(10-tika dormo inter provoj); mankas `fork`, do `ruli` kreas novan procezon
kaj `exec` anstataŭigas la nunan; la prompto estas `ligo:~>` kaj la
komandnomoj estas nur Esperantaj.

**Versio.** 0.7.3 (Fazo 4).

#### 1e. Fazo 5 — efektivigita (0.7.4)

**Purigado de `#[allow]`-oj.** M17 Fazo 1 aldonis du provizorajn
`#[cfg_attr(target_arch = "x86_64", allow(dead_code))]`-ojn en
`arkitekturo/komuna.rs`: `VirtioSpeco::Mmio` kaj `VirtioTransporto::nova_mmio`
ekzistas nur por `arm64`. Anstataŭ la permesiloj la MMIO-eroj nun estas baritaj
per `#[cfg(target_arch = "aarch64")]` — la varianto, la konstruilo, la
`mmio_reg`-modulo kaj la koncernaj `match`-branĉoj en `komuna.rs` kaj
`virtio_blk.rs`. Ankaŭ la `#[allow(clippy::mut_from_ref)]` de
`Kunhavigita::akiri` forfalis: `akiri` nun redonas krudan montrilon `*mut T`
(kiel `UnsafeCell::get`), kaj ĉiu alirejo derivas la referencon per eksplicita
`unsafe { &mut *… }`. Restas nur la antaŭkonstitucia modul-nivela
`cfg_attr(target_arch = "aarch64", allow(dead_code))` de `komuna.rs` (M15),
registrita en §9.3.

**Arm64 MMIO-vojo.** `QEMU_DISPLAY=none bash tools/run-qemu-arm.sh release`
elektas la MMIO-transporton de `virt`:

```
[konservado] virtio-blk (MMIO): 256 sektoroj, 512 bajtoj po sektoro
[konservado] virtio-blk: 64 sektoroj legitaj, haketo 0x0958f2eeba293047
[konservado] virtio-blk: skribo kaj restarigo (bone)
[dosiersistemo] SNDS: 6 dosieroj, 1 dosierujo. Haketo: 0x5aa97779fbdd1bcb
```

**Pordego kaj DI.** `just kontroli` nun lintas ankaŭ `horizonto` (la
Ligo-komandojn) kaj `saluto` por `aarch64-unknown-none`; DI plenumas la saman
`just kontroli` kaj poste `just konstrui-arm` por la liniigita `arm64-Image`.
La loka pordego finiĝis sen eraro per:

- `bash tools/versio.sh --kontroli` → `versio: ĉiuj dokumentaj lokoj kongruas kun 0.7.4`;
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --release -- -D warnings`;
- `cargo clippy -p mikerno --release --target aarch64-unknown-none -- -D warnings`;
- `cargo clippy -p horizonto -p saluto --release --target aarch64-unknown-none -- -D warnings`;
- `cargo build --workspace --release`.

**Lokaj rezultoj (2026-11-20, versio 0.7.4).**

| Vojo | Linio |
| --- | --- |
| x86_64 PVH | `[konservado] virtio-blk (PCI): 256 sektoroj, 512 bajtoj po sektoro`; `[dosiersistemo] SNDS: 6 dosieroj, 1 dosierujo. Haketo: 0xcd95864fee35a274`; `listi` -> `bonveno.txt 18 B TENILO 0x0001`, `horizonto.elf 94,7 KiB`, `saluto.elf 15,6 KiB`; `procezoj` -> `1 ŝelo Kuranta`, `2 fono Preta`; `ruli saluto.elf` -> `[kerno] nova procezo 3 lanĉita el SNDS: saluto.elf (enirpunkto 0x100000c31)`, `Procezo 3 lanĉita: saluto.elf`, `[saluto] saluton el la procezo 3; ĝis revido`; `fini` -> `[kerno] fina stato: 7 mortintaj, 0 pretaj, 0 blokitaj; 1447 tikoj` |
| arm64 Image | `[konservado] virtio-blk (MMIO): 256 sektoroj, 512 bajtoj po sektoro`; `[dosiersistemo] SNDS: 6 dosieroj, 1 dosierujo. Haketo: 0x5aa97779fbdd1bcb`; `listi` -> `horizonto.elf 91,6 KiB`, `saluto.elf 16,2 KiB`; `procezoj` -> `1 ŝelo Kuranta`, `2 fono Preta`; `ruli saluto.elf` -> `[kerno] nova procezo 3 lanĉita el SNDS: saluto.elf (enirpunkto 0x100000028)`; `fini` -> `[kerno] fina stato: 7 mortintaj, 0 pretaj, 0 blokitaj; 2128 tikoj` |

Ambaŭ vojoj havas nul `[horloĝo]`-liniojn dum la interagado, kaj la ŝelo kaj
la lanĉitaj procezoj malaperas antaŭ la fina kadra bilanco.

**Nuba DI (2026-11-20).** Runo
[#44707880735](https://github.com/makoto-lernanto/mikerno/actions/runs/44707880735)
ĉe `aeccbb4`: ĉiuj 43 taskoj verdaj — `kontroli-kaj-konstrui`, `kani-pretigi`
kaj la 41 pruvoj de la matrico `kani-kontroli`; la runo daŭris 9 min 42 s.

**Eldono.** [`v0.7.4`](https://github.com/makoto-lernanto/mikerno/releases/tag/v0.7.4)
(etikedo ĉe `aeccbb4`) enhavas `mikerno.iso` (SHA-256
`57928f8cff1e9541adf39162a67b45bafbe02333f44b7238324558dccf1b0058`) kaj
`mikerno-arm.iso` (SHA-256
`1b5bade0a86584f2c15a912e0c6122e5b3fd9a8e5bbcf27f48a2b23828c06674`). La du
ISO-oj estis konstruitaj el la puŝita kodo post la verda DI-runo kaj
praŝarĝitaj antaŭ la alŝuto; la retejo montras la version 0.7.4 kaj la
elŝutajn ligilojn al ĉi tiu etikedo.

**Versio.** 0.7.4 (Fazo 5).

#### 2. Evitindaj Eraroj (Konsiloj por la Arkitekto)

1.  **Virtio kaj Memoro-Bariloj**: Virtio-vicoj postulas striktan ordigon de skriboj. En Rust, uzu `core::sync::atomic::compiler_fence(Ordering::SeqCst)` antaŭ ol sciigi la aparaton pri novaj priskribiloj. Malsukceso kaŭzos silentan datuman korupton.
2.  **SMAP/SMEP en Ring 3**: Kiam la ŝelo (Ring 3) petas al la kerno legi dosieron, la kerno ne povas rekte skribi al la uzanta bufrujo sen `STAC`-fenestro. Uzu provizoran kernan bufrujon, kopiu la datumojn, kaj transdonu ilin per `SYS_RICEVI` (IK) aŭ kopiu ilin al la uzanta spaco per sekura `kopii_al_uzanto` funkcio.
3.  **SNDS Bilda Generado**: La `tools/krei_snds_img.sh` skripto devas esti sendependa de platformo (uzu `python3` anstataŭ `bash`-specifaj iloj se eble), por ke DI en GitHub Actions (Ubuntu) kaj loka WSL2 produktu identajn haketojn.
4.  **Mortigo de la Ŝelo**: Se la ŝelo mem mortas (`SYS_FINI`), la sistemo ne havas uzant-interfacon. La kerno devas havi specialan kazon: se procezo 1 (la ŝelo) mortas, la kerno aŭtomate lanĉas ĝin denove el SNDS.

#### 3. Akceptkriterioj

| Kriterio | Stato | Pruvo (Elĉerpaĵo de QEMU) |
| :--- | :--- | :--- |
| `virtio-blk` legas blokojn | Plenumita (Fazo 1) | `[konservado] virtio-blk: 64 sektoroj legitaj, haketo 0xc139f0538c943325`; skribo kaj restarigo verdaj (PCI kaj MMIO) |
| SNDS estas muntita kaj legebla | Plenumita (Fazo 2) | `[dosiersistemo] SNDS: 4 dosieroj, 1 dosierujo. Haketo: 0x3ba743bb3a5561c3`; `[dosiersistemo] legado (bone): bonveno.txt, 18 bajtoj` |
| `SYS_BRK` funkcias en Ring 3 | Plenumita (Fazo 3) | `[ring3] kupo: alokita 4096 bajtoj ĉe 0x102000000` (x86_64 kaj arm64) |
| `SYS_EXEC` anstataŭigas la procezon | Plenumita (Fazo 3) | `[kerno] exec: procezo 5 anstataŭigita per horizonto.elf (39648 bajtoj, enirpunkto 0x100002140)`; `[ring3] exec: nova bildo funkcias (procezo 5)` |
| Ŝelo startas kaj akceptas enigon | Plenumita (Fazo 4) | `[kerno] ŝelo startas kiel procezo 1; por fini: fini`; prompto `ligo:~> ` kun linia redaktado (historio, `Tab`, `Ctrl+C`, `Ctrl+L`) |
| `listi` kaj `legi` funkcias | Plenumita (Fazo 4) | `ligo:~> listi` -> `bonveno.txt 18 B TENILO 0x0001`, `horizonto.elf 94,7 KiB`, `notoj dosierujo 128 B` <br> `ligo:~> legi bonveno.txt` -> `│ Saluton, MiKerno!` kun `TENILO 0x0001` |
| `procezoj` kaj `mortigi` funkcias | Plenumita (Fazo 4) | `ligo:~> procezoj` -> `1 ŝelo Kuranta`, `2 fono Preta` <br> `ligo:~> mortigi 2` -> `[procezo] 2 detruita: 1 privataj PDPT-oj, PML4 0x261000, 45 kadroj liberigitaj`, `Procezo 2 (fono) finiĝis.`; `mortigi 1` rifuzata per `-1` |
| `ruli` startas novan ELF | Plenumita (Fazo 4) | `ligo:~> ruli saluto.elf` -> `[kerno] nova procezo 3 lanĉita el SNDS: saluto.elf (enirpunkto 0x100000c31)`; `[saluto] saluton el la procezo 3; ĝis revido` |
| `arm64` vojo restas verda | Plenumita (Fazo 4) | `QEMU_DISPLAY=none bash tools/run-qemu-arm.sh release` montras la saman interagadon per PL011; `[kerno] fina stato: 7 mortintaj, 0 pretaj, 0 blokitaj; 2840 tikoj` |
| `virtio-blk` MMIO funkcias sur `arm64` | Plenumita (Fazo 5) | `[konservado] virtio-blk (MMIO): 256 sektoroj, 512 bajtoj po sektoro`; `[konservado] virtio-blk: skribo kaj restarigo (bone)`; `[dosiersistemo] SNDS: 6 dosieroj, 1 dosierujo` |
| M17-aj `#[allow]`-oj forigitaj | Plenumita (Fazo 5) | `cargo clippy` sen `-A`/`#[allow]` por `mut_from_ref` nek por la MMIO-eroj de `komuna.rs` sur ambaŭ arkoj |

#### 4. Teknika Ŝuldo Post M17

| Prioritate | Ŝuldo | Rimedo |
| :--- | :--- | :--- |
| Alta | Neniu `fork`; nur `exec` | Post 1.0 (postulas kopiadon de adresaj spacoj) |
| Meza | SNDS estas nurlega | M17-poste: aldoni `skribi` kaj `krei` |
| Meza | Neniu IOMMU por `virtio` DMA | M20 (Aparata izolado) |
| Malalta | Ŝelo uzas polusan legadon por COM1 | Post 1.0: uzi interromp-bazitan I/O |

---

### M18 — Inĝeniera matureco

**Celo.** Ripetebla, pruvita kaj dokumentita projekto, preta por la eldono 1.0.
**Taskoj.** DI-matrico por QEMU (BIOS/UEFI, diversaj memoroj), aŭtomata
ISO-regenerado, `cargo-deny`, unuopaj testoj por sendependaj moduloj, purgado
de `#[allow]` kaj plibonigo de Ring 3-esceptoj.

#### 1. Fazoj de Efektivigo

##### Fazo 1: Unittestoj por arkitekture sendependaj moduloj (Versio 0.8.0)

**Celo.** Povi testi la kernan logikon sen QEMU, rekte sur la gastiganto.

**Enhavo**:
* Aldoni `#[cfg(test)]`-modulojn por: `MemoraMapo`, `Mesagujo`, `PretaVico`,
  `VirtuaAdreso`, `SNDS`, `Vekotemporizilo`.
* Krei novan Cargo-celon aŭ uzi `cargo test --target x86_64-unknown-none` (se
  eblas) aŭ abstrakti la hardvaron por ebligi `cargo test` sur
  `x86_64-unknown-linux-gnu`.
* Enkonduki simulitajn strukturojn (mock) por `KadraAlokilo` kaj `PaĝaTablo`
  por testi la superan logikon.

**Evitindaj eraroj**:
* **`no_std` kaj hardvaraj dependaĵoj:** Oni devas zorgeme apartigi la puran
  logikon (ekz. `Vekotemporizilo::enmeti`) de la hardvara stato. Uzu
  `trait`-ojn por abstrakti la memoron.
* **Statika stato:** Por testoj uzu `thread_local!` aŭ pasu la staton kiel
  argumentojn al la testotaj funkcioj, anstataŭ `static mut` aŭ `spin::Mutex`.

**Akceptkriterioj**:

| Kriterio | Stato | Pruvo |
| --- | --- | --- |
| Testoj ruliĝas sen QEMU | Jes | `just testoj` (aŭ `cargo test -p kernologiko --target <gastiganto>`) finiĝas kun `test result: ok. 61 passed`. |
| Kovrado de sendependaj moduloj | Jes | 61 testkazoj (≥ 20) en ses moduloj, inkluzive de plena/malplena vico, nevalida adreso kaj nedisigebla UTF-8. |
| Simulita `KadraAlokilo`/`PaĝaTablo` | Jes | `KadraAlokilo` fariĝis ĵenera laŭ la bitara grando kaj pruviĝas sur la produktaj metodoj (M9, 2026-11-21). M19 Fazo 1 (2026-11-22) faris la saman por `PaĝaTablo`: la indeksaj, PTE-kodigaj kaj privataj-subtabelaj reguloj loĝas en `kernologiko::pagado`, kaj la Kani-pruvoj alvokas la produktajn metodojn de ambaŭ malantaŭoj; vidu «1. Fazo 1 — efektivigita» en M19. |

##### Fazo 2: QEMU-matrico kaj aŭtomata ISO-regenerado (Versio 0.8.1)

**Celo.** Forigi la bezonon de permana ISO-konstruo kaj certigi, ke la kerno
funkcias en diversaj medioj.

**Enhavo**:
* Forigi `mikerno.iso` kaj `mikerno-arm.iso` el la deponejo (aldoni al
  `.gitignore`).
* Modifi `.github/workflows/di.yml` por konstrui la ISO-ojn kaj alŝuti ilin
  kiel `actions/upload-artifact`.
* Aldoni QEMU-matricon al DI:
  * `x86_64` BIOS (i440fx) + 256M
  * `x86_64` UEFI (OVMF, q35) + 256M
  * `x86_64` BIOS + 128M (minimuma memoro)
  * `arm64` Image (virt) + 256M
  * `arm64` UEFI (AAVMF) + 256M

**Evitindaj eraroj**:
* **TCG-malrapideco:** GitHub Actions uzas TCG (sen KVM). Uzu
  `timeout -k 10 60` por ĉiu QEMU-voko por eviti blokiĝon.
* **OVMF-pakaĵoj:** Certigu, ke la `apt-get install`-paŝo instalas `ovmf` aŭ
  `qemu-efi-aarch64`.
* **Artefaktaj limoj:** GitHub forigas artefaktojn post 90 tagoj; la retejo
  devas ligi al la GitHub-Eldono, ne al la CI-artefaktoj.

**Akceptkriterioj**:

| Kriterio | Stato | Pruvo |
| --- | --- | --- |
| ISO-oj ne estas en Git | Jes | `git ls-files | grep .iso` redonas nenion; `.gitignore` jam enlistigas `mikerno.iso` kaj `mikerno-arm.iso`. |
| DI generas kaj alŝutas ISO-ojn | Jes | La tasko `paki-iso` konstruis ambaŭ ISO-ojn kaj alŝutis la artefaktojn `iso-bildoj` kaj `arm64-bildoj` en la runo [#44746565075](https://github.com/makoto-lernanto/mikerno/actions/runs/44746565075). |
| QEMU-matrico estas verda | Jes | La kvin taskoj de `qemu-kontroli` sukcesis en la sama runo; ĉiu kombinaĵo atingis `[kerno] fina stato: ... mortintaj` sen `MALBONE`. |

##### Fazo 3: `cargo-deny` kaj permesila kontrolo (Versio 0.8.2)

**Celo.** Certigi, ke neniu malpermesita aŭ kopilefta permesilo eniras la
dependaĵaron.

**Enhavo**:
* Aldoni `cargo-deny` al la DI-ilaro.
* Krei `deny.toml` en la radiko de la deponejo.
* Agordi permesilajn regulojn: permesi MIT, Apache-2.0, BSD-3 kaj
  Unicode-DFS; malpermesi GPL, AGPL kaj LGPL (krom se statike ligita kaj
  permesita).
* Aldoni `cargo deny check` al `just kontroli` aŭ al aparta DI-paŝo.

**Evitindaj eraroj**:
* **Transitivaj dependaĵoj:** Uzu apartigon laŭ `[build-dependencies]` kaj
  `[dev-dependencies]` en `deny.toml`, por eviti falsajn pozitivojn.
* **Ĝisdatigoj:** Se la reto estas blokita, uzu `--offline` aŭ certigu retan
  aliron en CI.

**Akceptkriterioj**:

| Kriterio | Stato | Pruvo |
| --- | --- | --- |
| `cargo deny check` estas verda | Jes | `just permesiloj` la 2026-11-20 per cargo-deny 0.22.0: `advisories ok, bans ok, licenses ok, sources ok`, eksitkodo 0. En DI la tasko `permesiloj-kontroli` sukcesis en la runo [#44752511554](https://github.com/makoto-lernanto/mikerno/actions/runs/44752511554). |
| Neniu GPL/AGPL | Jes | La laborloko havas neniun eksteran dependaĵon (`Cargo.lock` listigas nur la kvin membrojn), do neniu GPL/AGPL/LGPL-pakaĵo eniras la grafon; la listo `allow` ilin ne enhavas. |

**Efektivigo (0.8.2).** La radika `deny.toml` permesas nur MIT, Apache-2.0,
BSD-3-Clause kaj Unicode-DFS-2016; ĉio ne listigita estas rifuzata, do GPL,
AGPL kaj LGPL ne trapasas sen eksplicita `[[licenses.exceptions]]`-ero kun
kialo. `[graph] exclude-dev = true` kaj `[licenses] include-dev = false` tenas
`[dev-dependencies]` ekster la kontrolo, dum `include-build = true` gardas
`[build-dependencies]`. La `path`-dependaĵoj estas markitaj `publish = false`
(do `allow-wildcard-paths` validas por ili), `[advisories]` rifuzas
neflegatajn kaj nesolidajn kreaĵojn, `[sources]` rifuzas nekonatajn registrojn
kaj git-fontojn, kaj `[bans]` malpermesas `*`-postulojn. Loke la kontrolon
ebligas `just permesiloj`; en DI aparta tasko `permesiloj-kontroli` instalas
`cargo-deny` kaj rulas `cargo deny check`, do `just kontroli` restas rulebla
sen la ilo. Ĉar la laborloko nun havas neniun eksteran dependaĵon, la kontrolo
estas precipe gardo por estontaj aldonoj.

**Nuba DI (2026-11-20).** La runo
[#44752511554](https://github.com/makoto-lernanto/mikerno/actions/runs/44752511554)
ĉe `8486228` havas 53 verdajn taskojn, inkluzive la novan
`permesiloj-kontroli`. Unu QEMU-tasko (`x86_64 BIOS 128M`) unue estis nuligita,
ĉar `apt-get install` atingis la 15-minutan tempolimon de la tasko; post
`gh run rerun --failed` ĝi sukcesis sen kodŝanĝo.

**Eldono.** La Eldono
[v0.8.2](https://github.com/makoto-lernanto/mikerno/releases/tag/v0.8.2) montras
al `8486228` kaj enhavas ambaŭ ISO-ojn, konstruitajn el la puŝita kodo:

| Dosiero | SHA-256 |
| --- | --- |
| `mikerno.iso` | `f54869d990441837f23a9cb3eebd3ce7e0da124dfba47613bcb650e552b61a84` |
| `mikerno-arm.iso` | `0a0d458bfec705230013b168ae3e189328b3b742652e7f0e7c345cf898113623` |

La praŝarĝoj printis `[MiKerno] … v0.8.2!`, la saman pikselan haketon
`0xecf1f6dbe1421575` kaj la finan staton sen `MALBONE` (1008 tikoj sur
`x86_64`, 1007 sur `arm64`).

##### Fazo 4: Purgado de `#[allow]` kaj Ring 3-escepta izolado (Versio 0.8.3)

**Celo.** Plene konformi al la Kvalita Konstitucio (§9) kaj plibonigi la
robustecon de la kerno.

**Enhavo**:
* Forigi ĉiujn restantajn `#[allow(...)]`-ojn menciitajn en §9.3 (M15
  `aarch64` dead_code, strukturaj bufroj).
* Plibonigi la IDT-esceptajn traktilojn: `#UD`, `#DE` kaj `#OF` el Ring 3 ne
  devas haltigi la kernon (paniko), sed devas fini la procezon per
  `planisto::morti()`.
* Aldoni teston, kie `horizonto` intence kaŭzas `#UD` (per `ud2`) kaj
  kontrolu, ke la kerno pluvivas.

**Evitindaj eraroj**:
* **Malkaŝita morta kodo:** Forigi `#[allow(dead_code)]` povas kaŭzi
  `clippy`-erarojn; vere mortan kodon forigu, testan kodon ŝirmu per
  `#[cfg(test)]`.
* **Escepta purigo:** Post Ring 3-escepto la programa montrilo montras al la
  kulpa instrukcio; la kerno ne rajtas reeniri ĝin (senfina buklado) — voku
  `planisto::morti()` rekte el la traktilo.

**Akceptkriterioj**:

| Kriterio | Stato | Pruvo |
| --- | --- | --- |
| Neniu senjusta `#[allow]` | Jes | `grep -r "#\[allow" mikerno/src` (same por la ceteraj membroj) redonas nenion. La ritmaj bufroj uziĝas per `core::ptr::addr_of!`, la platformaj eroj estas ŝirmitaj per `cfg(target_arch = ...)` aŭ forigitaj. |
| Ring 3 `#UD` ne mortigas la kernon | Jes | `[eraro] procezo 3: nevalida instrukcio ĉe rip=0x…`; poste `[kerno] #UD-izolado (bone): procezo 3 malaperis; la kerno pluvivas` kaj `[kerno] fina stato: 7 mortintaj, 0 pretaj, 0 blokitaj` en QEMU (x86_64: 1018 tikoj, arm64: 1012). |

**Efektivigo (0.8.3).** Ĉiuj `#[allow(dead_code)]`-oj malaperis. La
ritmaj bufroj (`KernaStako`, `FadenaStako`, `Kernostako`) ne plu bezonas
`allow`: la stakpinto venas el `core::ptr::addr_of!`, kiu legas la kampon per
`unsafe`-bloko kun `SAFETY`-kialo. Aliaj eroj estis vere platformaj aŭ mortaj:
`VirtioSpeco::Pcia`, `nova_pcia`, la PCI-registroj kaj la bajtaj legiloj
ŝirmiĝas per `cfg(target_arch = "x86_64")`, same `EsceptoTipo`,
`SistemvokaKadro` kaj `EniraEraro`; la neuzata `SistemvokaKadro`-implemento
por `arm64` anstataŭiĝis per tri propraj metodoj (`numero`, `el_uzanto`,
`agordi_rezulton`), kaj la mortaj volvaĵoj `liberigi`/`doni` el
`horizonto/src/biblioteko.rs` foriĝis.

La escepta politiko nun apartigas `#DE` (vektoro `0`), `#OF` (`4`) kaj `#UD`
(`6`) al la uzanta procezo: `escepto_speco` redonas `DividaEraro`,
`TrooEraro` aŭ `NevalidaInstrukcio`, kaj `trakti_escepton` vokas
`planisto::morti()` anstataŭ `halti()`. Sur `arm64` la `ESR_EL1.EC=0`
(nekonata kaŭzo, inkluzive `UDF`) aldoniĝis al la EL0-abortoj.

Por la testo `horizonto` ricevis `REĜIMO_NEVALIDA`; ĝi plenumas `ud2`
(`x86_64`) aŭ `udf #0` (`arm64`). La kerno preparas trian procezon (id `3`)
kune kun la viktimo kaj la spiono, kaj post la observa periodo kontrolas, ke
ĝi malaperis. Loka praŝarĝo:
`[ring3] procezo 3: intence plenumas nevalidan instrukcion`,
`[eraro] procezo 3: nevalida instrukcio ĉe rip=0x0000000100002e75,
erarkodo=0x0; la procezo estas mortigata`,
`[kerno] #UD-izolado (bone): procezo 3 malaperis; la kerno pluvivas`.
La kontrolilo `tools/kontroli-qemu.sh` finiĝis sen `MALBONE` sur ambaŭ arkoj.

**Nuba DI (2026-11-20).** La runo
[#44765240714](https://github.com/makoto-lernanto/mikerno/actions/runs/44765240714)
ĉe `01fde44` havas 53 verdajn taskojn. Denove unu QEMU-tasko
(`x86_64 UEFI 256M`) estis nuligita, ĉar `apt-get install` atingis la
15-minutan tempolimon de la tasko; post `gh run rerun --failed` ĝi sukcesis
sen kodŝanĝo.

**Eldono.** La Eldono
[v0.8.3](https://github.com/makoto-lernanto/mikerno/releases/tag/v0.8.3) montras
al `01fde44` kaj enhavas ambaŭ ISO-ojn, konstruitajn el la puŝita kodo:

| Dosiero | SHA-256 |
| --- | --- |
| `mikerno.iso` | `8ccb6a3bf8bffbc58ee794de56539168aca19c43868816ad3d986c4fa1ed9b49` |
| `mikerno-arm.iso` | `34b09fa55b2f12b1cc87783e2d5297c312f81eeb714cd27b3ac538f9ce4eeae3` |

La praŝarĝoj printis `[MiKerno] … v0.8.3!`, la saman pikselan haketon
`0xecf1f6dbe1421575`, `[kerno] #UD-izolado (bone)` kaj la finan staton sen
`MALBONE` (1023 tikoj sur `x86_64`, 1016 sur `arm64`).

##### Fazo 5: Dokumentara sinkronigo kaj 1.0-preteco (Versio 0.8.4)

**Celo.** Certigi, ke la dokumentaro perfekte spegulas la kodon kaj ke ĉiuj
1.0-kriterioj estas plenumitaj.

**Enhavo**:
* Ĝisdatigi `README.md` kaj `docs/VORTARO.md` por la novaj Ligo-komandoj,
  `SYS_BRK`, `SYS_EXEC` kaj `SYS_LANĜI`.
* Krei skripton `tools/dokumentaro.sh`, kiu kontrolas, ĉu la sistemvokaj
  numeroj en `libmikerno` kongruas kun la dokumentaro.
* Revizii §8 (Difino de «1.0») kaj marki ĉiujn punktojn kiel plenumitajn.
* Prepari la anoncon por la eldono 1.0.

**Evitindaj eraroj**:
* **Mana sinkronigo:** Ne lasu la dokumentaron esti redaktata mane, se ĝi
  povas esti generata; uzu `rustdoc` aŭ skriptojn por eltiri la sistemvokajn
  tabelojn el `libmikerno`.
* **Versia malkongruo:** Certigu, ke `tools/versio.sh` ankaŭ kontrolas la
  novajn dokumentajn dosierojn.

**Akceptkriterioj**:

| Kriterio | Stato | Pruvo |
| --- | --- | --- |
| Dokumentaro kongruas kun kodo | Jes | `bash tools/dokumentaro.sh --kontroli` -> `dokumentaro: 20 sistemvokoj kongruas kun README.md kaj docs/VORTARO.md`; la kontrolo estas parto de `just kontroli`. |
| Ĉiuj 1.0-kriterioj plenumitaj | Jes | La tabelo en §8 havas nur «Plenumita»-staton, ĉiu kun pruvo. |

**Efektivigo (0.8.4).** La nova `tools/dokumentaro.sh --kontroli` eltiras
ĉiun `pub const SYS_*: usize = N;` el `libmikerno/src/syscall.rs` kaj serĉas
la parojn `SYS_X = N` aŭ `SYS_X` (N) en `README.md` kaj `docs/VORTARO.md`;
malkongrua aŭ mankanta numero haltigas la pordegon per la nova celo
`kontroli-dokumentaron`. README nun listigas la numerojn `1`–`20`, la startajn
reĝimojn `2`–`7`, tabelon de la Ligo-komandoj kaj la ĝustigitan limigon
«neniu `fork`» ( `SYS_LANĜI` kaj `SYS_EXEC` ekzistas); VORTARO ricevis la
terminojn por `ENIGI`, `LISTI`, `LEGI`, `PROCEZOJ`, `MORTIGI` kaj `LANĜI`.
§8 estis reviziita kaj ĉiuj ses kriterioj havas pruvon. La prepara anonco
`docs/ANONCO-1.0.md` priskribas la eldonon 1.0 kaj ĝian kontrolan liston;
`tools/versio.sh --kontroli` nun kovras ankaŭ ĝin.

Loka pordego: `just kontroli` finiĝis sen eraro (61 unu-testoj, `fmt`, ambaŭ
`clippy`-vokoj, konstruo), kaj ambaŭ ISO-oj el 0.8.4 praŝarĝiĝis senkape sen
`MALBONE`: `[MiKerno] … v0.8.4!` kun `#UD-izolado (bone)` kaj
`fina stato: 7 mortintaj, 0 pretaj, 0 blokitaj` (1018 tikoj sur `x86_64`,
1014 sur `arm64`).

**Nuba DI (2026-11-21).** La runo
[#44905256498](https://github.com/makoto-lernanto/mikerno/actions/runs/44905256498)
ĉe `5ff93eb` havas 53 verdajn taskojn, inkluzive la novan
`kontroli-dokumentaron`-paŝon en `kontroli-kaj-konstrui` kaj la kvin
QEMU-kombinaĵojn; neniu tasko estis nuligita aŭ ripetita.

**Eldono.** La Eldono
[v0.8.4](https://github.com/makoto-lernanto/mikerno/releases/tag/v0.8.4) montras
al `5ff93eb` kaj enhavas ambaŭ ISO-ojn, konstruitajn el la puŝita kodo:

| Dosiero | SHA-256 |
| --- | --- |
| `mikerno.iso` | `11f493d0a5f594e3fb14d032fa2ec0013dc709ebf2d70b5cb2f8ebfaaf35d428` |
| `mikerno-arm.iso` | `8837bad810fef80c454128f660f0335b9b5e053d03a8c1705c64bdc5f28b6016` |

La praŝarĝoj printis `[MiKerno] … v0.8.4!`, la saman pikselan haketon
`0xecf1f6dbe1421575`, `[kerno] #UD-izolado (bone)` kaj la finan staton sen
`MALBONE` (1018 tikoj sur `x86_64`, 1014 sur `arm64`).

##### Fazo 6: Hejma dosierujo, `iri` kaj relativaj vojoj (Versio 0.8.5)

**Celo.** Ligo ricevu veran laboran dosierujon kun Linux-simila hejma
dosierujo. La signo `~` en la invito estu la hejma dosierujo mem, ne fiksa
glifo; kiam `iri` ŝanĝas la dosierujon, `~` malaperu aŭ reaperu laŭ la nova
pozicio, same kiel en bash.

**Enhavo**:
* Aldoni al la SNDS-bildo la dosierujon `/hejmo` kun `bonveno.txt` kaj
  `notoj/unua.txt`.
* Krei la puran funkcion `kunigi` en nova modulado `kernologiko::vojo`, kiu
  solvas relativan vojon kontraŭ la nuna dosierujo (`iri ..`, `.`, `~` kaj
  `~/…`) sen dependi de la kerno; ĝi ricevas `#[cfg(test)]`-kazojn.
* Ligo tenu la nunan dosierujon (bufro kun `VOJA_MAKSIMO`) kaj startu en
  `/hejmo`. La invito montriĝu kiel `ligo:~>`, `ligo:~/notoj>`,
  `ligo:/notoj>` aŭ `ligo:/>` laŭ la sama regulo kiel bash.
* Novaj komandoj `iri <vojo>` (ŝanĝi la dosierujon post ekzisto-kontrolo) kaj
  `kie` (montri la plenan vojon). Ĉiuj vojo-ricevantaj komandoj (`legi`,
  `listi`, `ruli`, `iri`) komprenu relativajn vojojn kaj `~`.
* Ĝisdatigi la helpon, `KOMANDOJ`, `README.md`, `docs/VORTARO.md`,
  `docs/FLUOU.md` (§8.1, §8.3 kaj la regulon L07) kaj la konservadan
  dokumentaron pri la nova bilda dosierujo.

**Evitindaj eraroj**:
* **Fiksa invito:** Ne printu `ligo:~>` kiel konstanton; la signo `~` devas
  deveni el la nuna dosierujo, alie `iri` montrus malveran pozicion.
* **Duobla solvado:** La voja solvado restu nur en `kernologiko::vojo`; la
  ŝelo kaj la kerno ne ripetu la regulojn per apartaj bukloj.
* **Trafado ekster la radiko:** `..` ĉe `/` restu `/`; la solvilo neniam
  produktu vojon, kiu eliras la radikon.

**Akceptkriterioj**:

| Kriterio | Stato | Pruvo |
| --- | --- | --- |
| `~` sekvas la nunan dosierujon | Jes | QEMU: `ligo:~>` → `iri notoj` → `ligo:~/notoj>` → `kie` → `/hejmo/notoj`; `iri ../../..` → `ligo:/>` kaj `kie` → `/`; `iri ~` revenas al `ligo:~>`. |
| Relativaj vojoj kaj `..` | Jes | En `/notoj`, `listi ..` listigas `/` kaj `legi ../bonveno.txt` montras `/bonveno.txt`; `iri /nenio` raportas `la dosierujo ne ekzistas` kaj `kie` restas `/notoj`; `iri /hejmo/bonveno.txt` raportas `ne estas dosierujo`. |
| La solvilo estas unuigita | Jes | `kernologiko::vojo` havas 10 unu-testojn (relativaj, absolutaj, `~`, `.`, `..`, radika limo, UTF-8, tro longa bufro); entute 71 testoj kaj `just kontroli` verdas. |

**Efektivigo (0.8.5).** La nova `kernologiko::vojo` liveras `HEJMO`
(`/hejmo`), `VOJA_MAKSIMO`, `VojaEraro`, `kunigi` kaj `por_invito`. `kunigi`
atentas absolutajn vojojn, `~`/`~/…`, `.` kaj `..`; ĝi normaligas oblajn
skladojn kaj haltas ĉe la radiko. `por_invito` redonas `~` en la hejmo, `~/…`
sub ĝi kaj alie la plenan vojon. La SNDS-bildo ricevis `/hejmo/bonveno.txt` kaj
`/hejmo/notoj/unua.txt`.

Ligo alokas apartan 160-bajtan bufron por la nuna dosierujo kaj startas en
`/hejmo`. Ĉiu el `listi`, `legi`, `ruli` kaj `iri` solvas sian argumenton per
`kunigi` antaŭ la sistemvoko; `iri` sen argumento revenas al `~`, kaj sukceso
postulas, ke `SYS_LISTI` agnoskas la celon kiel dosierujon. `kie` montras la
plenan vojon. `KOMANDOJ` kreskis de 19 al 21, do la helpo kaj `Tab`-kompletigo
listigas ankaŭ `iri` kaj `kie`. QEMU malkaŝis unuan version, kiu transdonis la
tutan bufron anstataŭ la validan longon; la riparo tranĉas la legatan slice-on
je `nuna_longo`, kaj la scenaro pruvas, ke la stato restas kohera post eraro.

Loka pordego: `just kontroli` finiĝis sen eraro (71 unu-testoj, `fmt`, ambaŭ
`clippy`-vokoj, konstruo). La ISO-oj konstruitaj el la puŝita kodo praŝarĝiĝis
senkape sen `MALBONE`: `[MiKerno] … v0.8.5!` kun la sama piksela haketo
`0xecf1f6dbe1421575` kaj `fina stato: 7 mortintaj, 0 pretaj, 0 blokitaj`
(1019 tikoj sur `x86_64`, 1020 sur `arm64`). Ilia SHA-256 estas
`6ac5a3855b873460bd2d7eaf22eee5b6d5260f85e28f4862fb748b087fffbd0f`
(`mikerno.iso`) kaj
`6c2943f82774bdfc4ab69296e9b5ed1de172c233587a88ad53c7988c217cb1e2`
(`mikerno-arm.iso`).

**Nuba DI (2026-11-21).** La runo
[#44908392008](https://github.com/makoto-lernanto/mikerno/actions/runs/44908392008)
ĉe `3f5f19e` havas 53 verdajn taskojn: `kontroli-kaj-konstrui`, la kvin
QEMU-kombinaĵojn, `miri-kontroli`, `permesiloj-kontroli`, `kani-pretigi` kaj
la tutan matricon `kani-kontroli`; neniu tasko estis nuligita aŭ malsukcesa.

**Rekonstruo post M9/M16 (2026-11-21).** La fermo de M9 kaj M16 (`a0d9257`)
rekonstruis ambaŭ ISO-ojn el la puŝita kodo; ili praŝarĝiĝis senkape sen
`MALBONE`, kun la sama piksela haketo `0xecf1f6dbe1421575` (1021 tikoj sur
`x86_64`, 1009 sur `arm64`; la tiko-nombro varias inter ruloj). La aktualaj
SHA-256 estas
`1eccaee95a519ba81bed20b6e9e7d00c88729eee25270cda906a980fe729cc58`
(`mikerno.iso`) kaj
`1eddee6ec855cb0dc5a3b557c0db13fdfeb75e6f6566aff53ba1adec3489366c`
(`mikerno-arm.iso`). La DI-runo
[#44913044319](https://github.com/makoto-lernanto/mikerno/actions/runs/44913044319)
ĉe `a0d9257` havas 53 verdajn taskojn.

**Eldono.** La Eldono
[v0.8.5](https://github.com/makoto-lernanto/mikerno/releases/tag/v0.8.5) montras
al `3f5f19e`; post M9/M16 ĝiaj ISO-oj estis rekonstruitaj el `a0d9257`:

| Dosiero | SHA-256 |
| --- | --- |
| `mikerno.iso` | `1eccaee95a519ba81bed20b6e9e7d00c88729eee25270cda906a980fe729cc58` |
| `mikerno-arm.iso` | `1eddee6ec855cb0dc5a3b557c0db13fdfeb75e6f6566aff53ba1adec3489366c` |

La praŝarĝoj printis `[MiKerno] … v0.8.5!`, la saman pikselan haketon
`0xecf1f6dbe1421575` kaj la finan staton sen `MALBONE` (1021 tikoj sur
`x86_64`, 1009 sur `arm64`; la tiko-nombro varias inter ruloj).

**Akceptkriterioj de la mejloŝtono.** Ĉiu tirpeto plenumas `fmt`, `clippy`,
`konstruo`, `kani` kaj la QEMU-smokan teston; la ISO estas artefakto de DI, ne
permana dosiero.

**Fermo (2026-11-21).** Ĉiuj ses fazoj de M18 estas plenumitaj: la host-testoj
(0.8.0), la QEMU-matrico kaj aŭtomata ISO-regenerado (0.8.1), `cargo-deny`
(0.8.2), la purgado de `#[allow]` kaj la Ring 3-escepta izolado (0.8.3), la
dokumentara sinkronigo (0.8.4) kaj la hejma dosierujo kun `iri`, `kie` kaj
relativaj vojoj (0.8.5). La lasta pruvo estas la runo
[#44908392008](https://github.com/makoto-lernanto/mikerno/actions/runs/44908392008)
kun 53 verdaj taskoj kaj la Eldono v0.8.5. La sola ne plene plenumita
subkriterio — la generika `KadraAlokilo`/`PaĝaTablo`-abstrakcio de Fazo 1 — estis
anstataŭita per la apartigo de la puraj moduloj en `kernologiko`;
`KadraAlokilo` mem fariĝis ĵenera laŭ la bitara grando kaj pruviĝas sur la
produktaj metodoj (M9, 2026-11-21). La `PaĝaTablo`-abstrakcio fermiĝis en M19
Fazo 1 (2026-11-22): la puraj reguloj transloĝis al `kernologiko::pagado` kaj
nova pruvaro trafas la produktajn metodojn de ambaŭ malantaŭoj.

#### 1a. Fazo 1 — efektivigita (0.8.0)

**Nova laborloka membro `kernologiko`.** La arkitekture sendependa logiko
translokiĝis el `mikerno/src` en apartan `no_std`-bibliotekon, kiu per
`#![cfg_attr(not(test), no_std)]` ekster testoj restas `no_std`, sed en
gastigantaj testoj rajtas uzi `std`. Ĝi enhavas la modulojn:

- `memoro` — `MemoraMapo`, `MemoraRegiono`, `RegionaTipo`, `Modulo` kaj la
  kapacitaj konstantoj;
- `adreso` — `VirtuaAdreso`, `FizikaAdreso`, `PaĝaPermesoj`, `PaĝaEraro`,
  `kontroli_fenestron` kaj la uzantfenestraj konstantoj;
- `preta_vico` — la cikla FIFO `PretaVico`;
- `mesagujo` — `Mesagujo`, `Ero`, `Eraro::Plena` kaj `MAKSAJ_MESAGOJ`;
- `vekotemporizilo` — la minimuma kupo `Vekotemporizilo`;
- `snds` — la bild-parsejo (`Inodo`, `Superbloko`, `haketi`, `ero_nomo`,
  `kontroli_inodon`) kun la FNV-1a-konstantoj.

La kerno nun nur re-eksportas ĉi tiujn nomojn, do la identigiloj en la cetera
kodo restas la samaj. La Kani-pruvoj de `kerno/ik.rs` kaj
`kerno/vekotemporizilo.rs` uzas la publikajn diagnozajn alirilojn `nombro()`,
`ero(i)` kaj `kohera()`, kiuj portas `#[doc(hidden)]` kaj estas mallarĝaj
legiloj sen efiko al la produkta konduto.

**Testoj.** Ses `#[cfg(test)]`-moduloj enhavas 61 testkazojn:
`memoro` 6, `adreso` 9, `preta_vico` 5, `mesagujo` 8, `vekotemporizilo` 8,
`snds` 25. Inter ili estas la limaj kazoj postulataj de la plano — plena
mesaĝujo rifuzas pliajn erojn, malplena vico redonas `None`, adreso trans la
uzanta fenestro estas rifuzata (`PaĝaEraro::NevalidaAdreso`), nevalidaj
superblokoj kaj inodoj, nedisigebla UTF-8 en ero-nomo, FNV-1a-kontrolvaloroj
kaj kohero de la kupo post pluraj operacioj. Rulado:

```
$ just testoj
running 61 tests
test result: ok. 61 passed; 0 failed
```

**Simulitaj `KadraAlokilo`/`PaĝaTablo`.** La plano proponis generikan
abstrakcion por ambaŭ. Tia ŝanĝo tuŝus dekojn da `PaĝaTablo`-alvokoj, sen
alporti novajn testkazojn: la puraj reguloj jam testiĝas per `kernologiko`.
`KadraAlokilo` solviĝis alie: ĝi nun estas ĵenera laŭ la bitara grando, do la
Kani-pruvoj alvokas la produktajn metodojn (M9). La `PaĝaTablo`-abstrakcio
fermiĝis en M19 Fazo 1 (2026-11-22): ĝiaj indeksaj, PTE-kodigaj kaj
privataj-subtabelaj reguloj loĝas en `kernologiko::pagado`, la posedregistro
`PrivatajSubtabeloj` estas ĵenera laŭ la vortnombro, kaj naŭ novaj pruvoj
trairas la produktajn metodojn de `x86_64` kaj `arm64`. La du akceptkriterioj
de la M18 Fazo 1 (sen QEMU, ≥ 20 kazoj) estis plenumitaj jam tiam.

**Pordego.** `just kontroli` nun komenciĝas per `just testoj`, kiu rulas
`cargo test -p kernologiko --target <gastiganto>`; DI uzas la saman resepton,
do la testoj estas parto de `kontroli-kaj-konstrui`. `tools/kodlinioj.sh`
nombriĝas ankaŭ `kernologiko/src` kaj preterlasas la `#[cfg(test)]`-blokojn,
ĉar ili ne eniras la kernan bildon. La loka pordego finiĝis sen eraro
(`bash tools/versio.sh --kontroli` → «ĉiuj dokumentaj lokoj kongruas kun
0.8.0», `just testoj` → 61 passed, `cargo fmt`, ambaŭ `clippy`-vokoj kaj
`cargo build --workspace --release`).

**Lokaj rezultoj (2026-11-20, versio 0.8.0; ISO-oj konstruitaj el la puŝita
kodo post la verda DI).**

| Vojo | Linio |
| --- | --- |
| x86_64 ISO (Limine) | `[MiKerno] Saluton, mi estas MiKerno v0.8.0!`; `[konservado] virtio-blk (PCI): 256 sektoroj, 512 bajtoj po sektoro`; `[dosiersistemo] SNDS: 6 dosieroj, 1 dosierujo. Haketo: 0x73e961eae12ef556`; `Ligo 0.1 — objekta ŝelo de Horizonto · ABI 2` |
| arm64 ISO (UEFI + ramfb) | `[MiKerno] Saluton, mi estas MiKerno v0.8.0!`; `[konservado] virtio-blk (MMIO): 256 sektoroj, 512 bajtoj po sektoro`; `[dosiersistemo] SNDS: 6 dosieroj, 1 dosierujo. Haketo: 0x65a91a437d299007`; `Ligo 0.1 — objekta ŝelo de Horizonto · ABI 2` |

La SNDS-haketoj diferencas de tiuj de 0.7.4, ĉar la aldonitaj
`horizonto.elf`/`saluto.elf` estis religitaj el la nova laborloko.

**Nuba DI (2026-11-20).** Runo
[#44729787782](https://github.com/makoto-lernanto/mikerno/actions/runs/44729787782)
ĉe `7a07b25`: ĉiuj 45 taskoj verdaj — `kontroli-kaj-konstrui`,
`kani-pretigi` kaj la 43 pruvoj de la matrico `kani-kontroli`; la runo
daŭris 4 min 50 s. La unuaj du runoj ĉe `f042ea0`/`e1bb430` montris, ke la
kombina pruvo `reenmeto_kaj_forigo` malaperas kun la liveranto ĉirkaŭ 20–26 s
post la dua propraĵa redukto, do la pruvo disiĝis en tri pli malgrandajn:
`reenmeto_konservas_la_kupon`, `forigo_konservas_la_kupon` kaj
`forigo_redonas_la_novan_limdaton`. La konduto de la kupo ne ŝanĝiĝis, kaj
`just testoj` restas la unua paŝo de la pordego.

**Eldono.** [`v0.8.0`](https://github.com/makoto-lernanto/mikerno/releases/tag/v0.8.0)
(etikedo ĉe `7a07b25`) enhavas `mikerno.iso` (SHA-256
`3f9b28f79a48bf0a7f5e1cfb80dcd69c14384a79bf09ab5db4986dde0a3dd7a9`) kaj
`mikerno-arm.iso` (SHA-256
`cb1477076aa10b96726bda0175b1cd2dfc36ff90c82be7e77721d1a522d3cb14`). La du
ISO-oj estis konstruitaj el la puŝita kodo kaj praŝarĝitaj antaŭ la alŝuto;
la retejo montras la version 0.8.0 kaj la elŝutajn ligilojn al ĉi tiu
etikedo.

**Versio.** 0.8.0 (Fazo 1).

---

#### 1a.1. Miri-kontrolo kaj sekurec-kontraktoj (0.8.0)

**Miri.** La resepto `just miri` rulas
`cargo +nightly miri test -p kernologiko --target <gastiganto>`, do la samaj 61
unu-testoj interpretiĝas per Miri anstataŭ per la ordinara rultempo. Miri
kaptas nedifinitan konduton, kiun ordinara testa rulo ne montras — legadojn
ekster limoj, malvalidajn montrilojn, malĝustan aliasing-on kaj
neinicializitajn valorojn. Hodiaŭ `kernologiko` mem ne enhavas `unsafe`-kodon;
la kontrolo gardas la testan kaj la venontan kodon. En DI ĝi estas aparta
tasko `miri-kontroli` (nokta Rust kun la komponantoj `miri` kaj `rust-src`),
sendependa de `kontroli-kaj-konstrui` kaj de la Kani-matrico. Loke ĝi postulas
la saman noktan ilĉenon:

```
$ rustup toolchain install nightly --profile minimal \
    --component miri --component rust-src
$ just miri
test result: ok. 61 passed; 0 failed
```

Loka rulado (2026-11-20) uzis `1.102.0-nightly` kaj `miri 0.1.0`; la 61
testoj pasis en 6,27 s post la unua Miri-konstruo.

**Sekurec-kontraktoj.** Ĉiu `unsafe fn` en la deponejo nun portas
sekurec-kontrakton kun la antaŭkondiĉoj, kiujn la alvokanto garantias
(`/// # Sekureco`, aŭ `/// # Safety` en la publika API de `libmikerno`), kaj
ĉiu `unsafe impl` portas `// SAFETY:`-komenton. Novaj kontraktoj:

| Loko | Funkcio | Kontrakto |
| --- | --- | --- |
| `x86_64/seria.rs` | `eligi`, `enigi` | Ring 0; validaj I/O-portoj de la pravalorizita UART. |
| `x86_64/mb2.rs` | `legi_u32`, `legi_u64` | Valida, alirebla multiboot-strukturo dum la tuta voko. |
| `kerno/planisto.rs` | `ŝanĝi` | Interrompoj malŝaltitaj; vivaj fadenaj identigiloj kaj registritaj `Kunteksto`-valoroj. |
| `libmikerno/src/syscall.rs` | `invoki` | La argumentoj restas validaj dum la voko; la rezerva varianto dokumentiĝis same. La titolo restas `# Safety`, ĉar Clippy postulas ĝin; la teksto estas en Esperanto. |
| `mikerno/src/kunhavigita.rs` | `unsafe impl Sync` | Unuprocesora nukleo; aliro nur kun interrompoj malŝaltitaj. |

La ceteraj `unsafe fn` jam havis kontrakton: `arkitekturo/mod.rs` (referencas
la konkretan efektivigon), `x86_64/uzanta.rs`, `x86_64/pagado.rs`,
`x86_64/planado.rs`, `arm64/uzanta.rs`, `arm64/pagado.rs`,
`arm64/planado.rs` kaj `kerno/procezo.rs`; `horizonto/src/ligo.rs` jam havis
`// SAFETY:`-komenton.

**Pordego.** `just kontroli` restas sen Kani kaj Miri kaj loke rulebla; DI
aligas la taskojn `miri-kontroli` (unu tasko) kaj `kani-kontroli` (po unu
pruvo). Tiel la pordego havas tri tavolojn: statika analizo kaj konstruo,
interpretita kontrolo de nedifinita konduto, kaj formala pruvo.

**Nuba DI kaj reŝuto (2026-11-20).** Runo
[#44736290645](https://github.com/makoto-lernanto/mikerno/actions/runs/44736290645)
ĉe `74cbdfc`: ĉiuj 46 taskoj verdaj (`kontroli-kaj-konstrui`,
`miri-kontroli`, `kani-pretigi` kaj la 43 pruvoj de `kani-kontroli`).
Post la verda DI la du ISO-oj estis rekonstruitaj el la puŝita kodo,
senkape praŝarĝitaj per `QEMU_DISPLAY=none` (`virtio-blk`, SNDS-haketo
`0x73e961eae12ef556` respektive `0x65a91a437d299007`, `Ligo 0.1`) kaj
alŝutitaj al la Eldono `v0.8.0` per `--clobber`. La priskribo de la Eldono
kaj ĉi tiu sekcio montras la novajn SHA-256-valorojn.

---

#### 1b. Fazo 2 — efektivigita (0.8.1)

**ISO-oj kiel DI-artefaktoj.** La deponejo jam ne enhavas la ISO-ojn:
`.gitignore` enlistigas `mikerno.iso` kaj `mikerno-arm.iso`, kaj
`git ls-files | grep .iso` redonas nenion. La nova DI-tasko `paki-iso`
konstruas ilin el la sama komitero, kiun kontrolas `kontroli-kaj-konstrui`:
ĝi instalas Rust 1.100.0 kun ambaŭ celaĵoj, `xorriso`, `dosfstools` kaj
`mtools`, rulas `just iso` kaj `just iso-arm`, kaj alŝutas la artefaktojn
`iso-bildoj` (ambaŭ ISO-oj) kaj `arm64-bildoj` (`mikerno.img`, `horizonto`,
`saluto`). Artefaktoj restas 90 tagojn; la retejo daŭre ligas al la
GitHub-Eldono, ne al la artefaktoj.

**QEMU-matrico.** La tasko `qemu-kontroli` elŝutas `iso-bildoj` kaj
`arm64-bildoj`, instalas `qemu-system-x86`, `qemu-system-arm`, `ovmf` kaj
`qemu-efi-aarch64`, kaj rulas kvin kombinaĵojn: `x86_64` BIOS (i440fx) kun
256M, `x86_64` UEFI (OVMF, q35) kun 256M, `x86_64` BIOS kun 128M, `arm64`
Image (`virt`) kun 256M kaj `arm64` UEFI (AAVMF) kun 256M. La matrico havas
`fail-fast: false`, do unu rompita medio ne kaŝas la ceterajn.

**Aŭtomata `fini`.** La kerno raportas la finan staton nur post kiam la ŝelo
finas, do simpla `timeout` nur atingus la prompton. La nova
`tools/kontroli-qemu.sh` atendas la Ligo-prompton `ligo:~>`, skribas `fini`
tra FIFO kaj poste validigas la protokolon: sukceso postulas
`[kerno] fina stato: … mortintaj`, malpermesas `MALBONE`, kaj akceptas la
finiĝajn kodojn 0 (PSCI-haltigo), 124 aŭ 137 (`timeout`). La limo estas
`timeout -k 10 60` por ĉiu QEMU-voko.

**Laŭstartaj variaĵoj.** `tools/run-qemu.sh` nun akceptas `QEMU_MASINO`
(ekz. `q35`), `QEMU_MEMORO` (ekz. `128M`) kaj `QEMU_UEFI=1`. Ĉe UEFI ĝi
serĉas OVMF en `/usr/share/OVMF` aŭ `/usr/share/edk2/ovmf`, kopias la
skribeblan `VARS`-stokon al `target/ovmf-vars.fd` kaj ligas ambaŭ per
`pflash`; se nur la kombinita `OVMF.fd` ekzistas, ĝi uziĝas per `-bios`.
`tools/run-qemu-arm.sh` akceptas `QEMU_MASINO` kaj `QEMU_MEMORO` por ambaŭ
la rekta `Image`-vojo kaj la UEFI-ISO.

**Lokaj rezultoj (2026-11-20).** Ĉiuj kvin kombinaĵoj praŝarĝiĝis senkape per
la nova kontrolilo kaj atingis la finan staton sen `MALBONE`:

| Kombinaĵo | Fina stato |
| --- | --- |
| `x86_64` BIOS 256M | `[kerno] fina stato: 6 mortintaj, 0 pretaj, 0 blokitaj; 1008 tikoj` |
| `x86_64` BIOS 128M | `[kerno] fina stato: 6 mortintaj, 0 pretaj, 0 blokitaj; 1012 tikoj` |
| `x86_64` UEFI 256M (q35) | `[kerno] fina stato: 6 mortintaj, 0 pretaj, 0 blokitaj; 1004 tikoj` |
| `arm64` Image 256M | `[kerno] fina stato: 6 mortintaj, 0 pretaj, 0 blokitaj; 1005 tikoj` |
| `arm64` UEFI 256M | `[kerno] fina stato: 6 mortintaj, 0 pretaj, 0 blokitaj; 1006 tikoj` |

La loka pordego `just kontroli` finiĝis sen eraro (61 unu-testoj, `fmt`,
ambaŭ `clippy`-vokoj kaj la laborloka konstruo). La ISO-oj estis rekonstruitaj
el la 0.8.1-kodo kaj praŝarĝitaj senkape: `x86_64` montras
`MiKerno v0.8.1` kaj `[kerno] fina stato: 6 mortintaj, 0 pretaj, 0 blokitaj;
1003 tikoj`, `arm64` same kun 1015 tikoj.

**Tipara riparo.** La kvar frapoj de la ekrana tiparo (8×16, 12×24, 16×32,
32×64) enhavis la bazajn ASCII-glifojn, la Esperantajn literojn kaj
`« » ‹ ›`, sed ne la simbolojn, kiujn uzas Ligo: la kadra `│`, la tabela
linio `─`, la malplena valoro `—`, la mezpunkto `·` kaj la erara `✕`
montriĝis kiel `?`. `tools/font/generi.py` kaj `mikerno/src/ekrano/fonto.rs`
nun havas 117 glifojn; la bazaj glifoj restis bajte identaj, do nur la ses
novaj aldoniĝis. La rastrumilo fortranĉis ankaŭ la lastan vicon aŭ kolumnon
de `─` kaj `│`, ĉar ties kovrado restis sub la sojlo; apudaj ĉeloj tiam ne
tuŝis unu la alian kaj la kadro aŭ la tabela linio aspektis punktita. La nova
`konekti_liniojn` elektas la vicojn (respektive kolumnojn), kiuj jam estas
almenaŭ duone plenaj, kaj plenigas ilin ĝis la randoj de la ĉelo en ĉiuj
kvar frapoj. Post la riparo `legi bonveno.txt`, `pri` kaj erara `legi`
montras la kvin simbolojn ĉe ambaŭ arkoj (x86_64 kaj arm64, 12×24-frapo ĉe
1280×800, la defaŭlta elekto), kaj la vertikala kadro de la karto estas
seninterrompa. La rekonstruitaj ISO-oj praŝarĝiĝis senkape per
`tools/kontroli-qemu.sh` kaj atingis
`[kerno] fina stato: 6 mortintaj, 0 pretaj, 0 blokitaj` kun 1012 (`x86_64`)
kaj 1021 (`arm64`) tikoj.

**Nuba DI (2026-11-20).** Runo
[#44746565075](https://github.com/makoto-lernanto/mikerno/actions/runs/44746565075)
ĉe `9e0c087`: ĉiuj 52 taskoj verdaj — `kontroli-kaj-konstrui`,
`miri-kontroli`, `kani-pretigi`, la 43 pruvoj de la matrico `kani-kontroli`,
`paki-iso` kaj la kvin taskoj de `qemu-kontroli`. La solaj anoncoj estis la
ĝeneralaj avertoj pri Node.js 20, kiuj ne rilatas la kodon.

**Eldono.**
[`v0.8.1`](https://github.com/makoto-lernanto/mikerno/releases/tag/v0.8.1)
(etikedo ĉe `9e0c087`) enhavas `mikerno.iso` (SHA-256
`294b9555cdd162639ac0e6637432ec836fb41d5394382617f266a554a819504b`) kaj
`mikerno-arm.iso` (SHA-256
`e8adbefb2f9f72cd08b307fa118edaa27c5a1b6b0b03f7b3d763738f1d2540a6`). La du
ISO-oj estis rekonstruitaj per `just iso` kaj `just iso-arm` el la puŝita
komitero kaj praŝarĝitaj per `tools/kontroli-qemu.sh`: `x86_64` atingis
`[kerno] fina stato: 6 mortintaj, 0 pretaj, 0 blokitaj; 1010 tikoj` kaj
`arm64` saman linion kun `1003 tikoj`, ambaŭ kun
`Ligo 0.1 — objekta ŝelo de Horizonto · ABI 2` sur la frambufo.

**Versio.** 0.8.1 (Fazo 2).

---

### M19 — Plena pruvaro kaj 1.0

**Celo.** Fermi la `0.8.x`-linion: forigi la lastan «Parte»-eron de M18,
frostigi la ABI-on, kompletigi la pruvokatalogon kaj publikigi `v1.0.0`.

**Taskoj.** Kvin fazoj; la kvar unuaj sekvas la mapadon `Fazo Y → 0.9.(Y−1)`,
kaj la lasta estas la eldono mem kun la versio `1.0.0`.

| Fazo | Versio | Enhavo | Akcepto |
| --- | --- | --- | --- |
| 1 | `0.9.0` | `PaĝaTablo`-abstrakcio kaj pruvoj | la «Parte»-ero de M18 fermita; novaj pruvoj verde |
| 2 | `0.9.1` | ABI-frosto: kontrakto pri grandezo kaj unu referenca tabelo | `const`-asertoj kaj unu-testoj verde; ABI 2 frostigita |
| 3 | `0.9.2` | Pruvokatalogo kaj plena pordega revizio | katalogo kongruas kun la `#[kani::proof]`-atributoj; DI kaj kvin QEMU-kombinaĵoj verde |
| 4 | `0.9.3` | Eldonkandidato por `1.0.0`: anonco, ISO-oj, haketoj | antaŭeldono kun ambaŭ ISO-oj; DI verda; SHA-256 kaj akceptaj linioj registritaj |
| 5 | `1.0.0` | Etikedo kaj publikigo | Plenumita: stabila Eldono `v1.0.0` kun ambaŭ ISO-oj; ambaŭ arkoj presas `v1.0.0` |

**Fazo 1 (0.9.0) — `PaĝaTablo`-abstrakcio kaj pruvoj.**

- La puraj reguloj de `PaĝaTablo` — indeksa malkompono de virtuala adreso,
  `PaĝaPermesoj` → PTE-bitoj kaj la trairo de privataj subtabeloj — ricevas la
  saman traktadon kiel `KadraAlokilo`: ĵenera aŭ pura tipo, kies produktajn
  metodojn alvokas la pruvoj.
- La novaj puraj reguloj ricevas `#[cfg(test)]`-kazojn en `kernologiko`.
- Kani-pruvoj sur la produktaj metodoj: aliniiĝo, W^X-kodigo, la identa
  konvertiĝo inter adreso kaj indekso kaj la kompleta liberigo de privataj
  subtabeloj.
- La vico «Simulita `KadraAlokilo`/`PaĝaTablo`» de M18 kaj la notoj «ĝis M19»
  fermiĝas.

**Akcepto.** `just kontroli` verda (inkluzive la novajn unu-testojn); la novaj
pruvoj aperas kaj sukcesas en la matrico `kani-kontroli`; `x86_64` kaj `arm64`
praŝarĝiĝas sen `MALBONE` kaj la frambufa haketo restas identa inter la arkoj;
la vico de M18 montras «Jes».

**Fazo 2 (0.9.1) — ABI-frosto.**

- `const`-asertoj en `libmikerno` (kaj unu-testoj en `kernologiko`) pri
  `size_of::<Tenilo>() == 4`, `size_of::<Mesago>() == 96` kaj `ABI_VERSIO == 2`.
- Unu referenca tabelo de la ABI 2 — numeroj `1`–`20`, argumentoj kaj
  erar-kodoj — ligita al la konstantoj de `libmikerno`.
- Deklaro, ke ABI 2 estas frostigita: post 1.0 ajna nekongrua ŝanĝo postulas
  `ABI_VERSIO = 3`.

**Akcepto.** La asertoj kompiliĝas por ambaŭ celoj; unu-testo legas la
konstantojn kaj pruvas la unikecon de la 20 numeroj; `tools/dokumentaro.sh
--kontroli` restas verda; la semantiko de ĉiu sistemvoko estas senŝanĝa.

**Fazo 3 (0.9.2) — Pruvokatalogo kaj plena pordego.**

- La pruvokatalogo en §3 ricevas unu vicon por ĉiu `#[kani::proof]` kun la
  modula dosiero, la pruvata invarianto kaj la DI-tasko.
- `tools/dokumentaro.sh --kontroli` komparas la nombron da katalogo-vicoj kun
  la nombro da `#[kani::proof]`-atributoj en la deponejo.
- Plena revizio de `di.yml`: `kontroli-kaj-konstrui`, `miri-kontroli`,
  `permesiloj-kontroli`, `kani-kontroli`, `paki-iso` kaj la kvin
  `qemu-kontroli`, sen nuligita aŭ preterlasita tasko.

**Akcepto.** La katalogo kaj la atributoj kongruas; `just kontroli` kaj la
tuta DI-matrico estas verdaj; la kvin QEMU-kombinaĵoj atingas
`[kerno] fina stato:` sen `MALBONE`.

**Fazo 4 (0.9.3) — Eldonkandidato.**

- Revizii kaj datigi `docs/ANONCO-1.0.md` (ankoraŭ kiel «prepara»),
  sinkronigi `README.md`, konstrui `just iso` kaj `just iso-arm` el la puŝita
  komitero, praŝarĝi ambaŭ per `tools/kontroli-qemu.sh` kaj registri la
  SHA-256-valorojn kaj la akceptajn liniojn.
- Prepari la priskribon de la Eldono kun la du haketoj kaj la ĉefaj akceptaj
  linioj.

**Akcepto.** Ambaŭ ISO-oj praŝarĝiĝas sen `MALBONE`; la valoroj aperas en ĉi
tiu dokumento; `just kontroli` kaj la DI-matrico restas verdaj.

**Fazo 5 (1.0.0) — Etikedo kaj publikigo.**

- `[workspace.package] version` → `1.0.0`, poste
  `bash tools/versio.sh --ĝisdatigi`; plena pordego kaj DI el la puŝita kodo.
- Rekonstrui ambaŭ ISO-ojn, kontroli ilin kaj publikigi la Eldonon `v1.0.0`
  (ne antaŭeldono) kun ambaŭ aktivaĵoj kaj iliaj SHA-256-valoroj.
- Publikigi la anoncon (forigi la staton «prepara») kaj marki M19 kiel
  «Plenumita» en la superrigardo.

**Akcepto.** La kerno presas `MiKerno v1.0.0` ĉe ambaŭ arkoj kaj ambaŭ
praŝarĝaj vojoj; `tools/versio.sh --kontroli` kongruas ĉie kun `1.0.0`; la
Eldono `v1.0.0` estas la plej nova kaj enhavas `mikerno.iso` kaj
`mikerno-arm.iso`; la anonco estas publikigita kaj M19 montriĝas «Plenumita».

**Versinoto.** Fazo 5 escepte uzas `1.0.0` anstataŭ la formo `0.9.4`, kiun
donus la mapado, ĉar 1.0 estas la cellinio; la fazoj 1–4 sekvas la regulon.

**Akceptkriterioj de la mejloŝtono.** Ĉiuj kvin paŝoj de la eldona kontrolo en
`docs/ANONCO-1.0.md` plenumitaj: `just kontroli` verda, la tuta DI-matrico
verda, ambaŭ ISO-oj praŝarĝitaj sen `MALBONE`, la valoroj registritaj kaj la
etikedo `v1.0.0` publikigita. La ses kriterioj de §8 estas jam plenumitaj.

**Fazo 5 — efektivigita (1.0.0, 2026-11-27).** `just kontroli` sukcesis (83
host-testoj, 20 sistemvokoj, 52 Kani-pruvoj, formato, Clippy kaj konstruo).
La puŝita komitero `80c68b5` ricevis verdan DI
([run 45966362011](https://github.com/makoto-lernanto/mikerno/actions/runs/45966362011)):
62 el 62 taskoj sukcesis. El tiu komitero estis rekonstruitaj la ISO-oj; ĉiuj
kvar QEMU-praŝarĝoj montris
`MiKerno v1.0.0`, atingis Ligo kaj la finan staton sen `MALBONE`; la ISO-oj
havis la saman pikselan haketon `0xecf1f6dbe1421575`.
La ISO-oj estis rekonstruitaj el la puŝita, DI-verda komitero kaj
revalidigitaj antaŭ la stabila publikigo; la Eldono `v1.0.0` enhavas ambaŭ.

| ISO | SHA-256 | Fina stato |
| --- | --- | --- |
| `mikerno.iso` (`x86_64`) | `096cbde4bc8a5790bb4455455d80d3ceae626655deba758ddd0de0f73a66aff8` | `7 mortintaj, 0 pretaj, 0 blokitaj; 1017 tikoj` |
| `mikerno-arm.iso` (`arm64`) | `721038a2bf0351c718c3dcd47495d4667f7a8988cfd2242ac1e3b495ad9e87d9` | `7 mortintaj, 0 pretaj, 0 blokitaj; 1020 tikoj` |

La rekta PVH-praŝarĝo atingis la finan staton post 1024 tikoj; la rekta
arm64 `Image`-praŝarĝo post 1021 tikoj. La anonco estas publikigita kaj M19
estas plenumita.

#### 1. Fazo 1 — efektivigita (0.9.0)

**Puraj reguloj en `kernologiko::pagado`.** Nova modulo (`kernologiko/src/pagado.rs`)
entenas la arkitekture sendependan parton de ambaŭ paĝtabelaj malantaŭoj:

- `NIVELOJ`, `EROJ`, `aliniiĝinta`, `nivela_amplekso`, `paĝa_indekso` kaj
  `indeksa_bazo` — la malkompono de virtuala adreso en kvar 9-bitajn indeksojn
  kaj la inversa uzo ĉe la uzanta fenestro;
- `PrivatajSubtabeloj<const VORTOJ: usize = 8>` — posedregistro de ĝis 512
  privataj subtabeloj per bitbildo, kun `registri`, `malregistri`, `estas`,
  `indeksoj`, `nombro` kaj `malplena`; la produktaj malantaŭoj uzas la
  implicitan grandecon, la pruvoj uzas malgrandan;
- `pagado::x86_64` — la PTE-bitoj (`PREZENTA`, `SKRIBEBA`, `UZANTA`,
  `NEKAŜEBLA`, `GRANDA`, `NE_PLENUMEBLA`), la adresaj maskoj, `PRIVATAJ_VORTOJ`,
  `permesaj_eroj` kaj `permesoj_el_ero`;
- `pagado::arm64` — la priskribaj bitoj (`BLOKO`, `TABELO`, `PAĜO`, `AF`,
  `SH_ENA`, `PXN`, `UXN`, `AP_EL0`, `AP_RO`, `ATTR_MASK`, `ATTR_APARATO`), la
  adresaj maskoj, `atributo` kaj `el_descriptor`.

`mikerno/src/arkitekturo/x86_64/pagado.rs` kaj `…/arm64/pagado.rs` nun importas
ĉion ĉi; iliaj lokalaj konstantoj kaj helpiloj malaperis. La `x86_64`-vojo
registras kaj malregistras la privatajn `PDPT`-ojn per `PrivatajSubtabeloj`, kaj
la `arm64`-vojo trairas la saman registron per `indeksoj()` dum `detruu`.

**Unu-testoj.** Dek novaj `#[cfg(test)]`-kazoj en `kernologiko` kovras la
aliniiĝon, la indeksan inverson, la limojn de la tabelo, la registradon sen
duplikatoj kaj ekster la kapacito, la traireblon de `indeksoj()`, kaj la
reverseblon kaj W^X-on de la permesoj sur ambaŭ arkoj. Entute 81 host-testoj.

**Kani-pruvoj.** Naŭ novaj pruvoj alvokas la produktajn metodojn; la katalogo
kreskas de 43 al 52:

- `x86_64`: `adreso_malkomponiĝas_en_kvar_nivelojn`,
  `indekso_kaj_bazo_estas_inversaj`, `permesoj_kaj_eroj_estas_reverseblaj`,
  `politikaj_permesoj_respektas_wx`,
  `ero_konservas_la_aliniiĝon_de_la_fizika_adreso` kaj
  `privataj_subtabeloj_estas_plene_liberigitaj`;
- `arm64`: `arm_permesoj_kaj_priskriboj_estas_reverseblaj`,
  `arm_politikaj_permesoj_respektas_wx` kaj
  `arm_folio_konservas_la_aliniiĝon`.

La tri `arm64`-pruvoj loĝas en `arkitekturo::komuna`, ĉar la `arm64`-modulo
mem ne kompiliĝas sur la gastiganto, kie rulas Kani; ili alvokas la produktajn
regulojn el `kernologiko::pagado::arm64`. Tiel ĉiuj 52 pruvoj aperas en la
matrico.

**Lokaj rezultoj (2026-11-22, versio 0.9.0).** `just kontroli` finiĝis sen
eraro: 81 host-testoj, `fmt`, du `clippy`-vokoj (laborloko kaj
`aarch64-unknown-none`) kaj `cargo build --workspace --release`.
`just iso` kaj `just iso-arm` konstruitaj el la laborarbo; ambaŭ praŝarĝiĝis per
`QEMU_DISPLAY=none` sen `MALBONE` kaj liveris la saman pikselan haketon
`0xecf1f6dbe1421575` (1280x800, 32 bitoj/pikselo, tiparo 12x24). La Ring
0-kodo mezuriĝas je 12 155 kodo-linioj (65 dosieroj).

**Nuba DI (2026-11-22).** La unua runo
[#45010762187](https://github.com/makoto-lernanto/mikerno/actions/runs/45010762187)
ĉe `3c902c9` malkovris tajperaron en la pruvmodulo (`PaĝaPermesos` anstataŭ
`PaĝaPermesoj`), kiun la ordinara konstruo ne kompilas. La dua runo
[#45022205997](https://github.com/makoto-lernanto/mikerno/actions/runs/45022205997)
ĉe `af24eed` estis verda, sed havis nur 49 pruvojn, ĉar la `arm64`-modulo ne
kompiliĝas sur la gastiganto. Post la transloĝigo de la tri `arm64`-pruvoj al
`arkitekturo::komuna`, la tria runo
[#45022757323](https://github.com/makoto-lernanto/mikerno/actions/runs/45022757323)
ĉe `71854ce` havis 62 verdajn taskojn, inkluzive ĉiujn 52 pruvojn de la matrico
`kani-kontroli`.

**Eldono.** [`v0.9.0`](https://github.com/makoto-lernanto/mikerno/releases/tag/v0.9.0)
(etikedo ĉe `71854ce`) enhavas `mikerno.iso` (SHA-256
`78a9cad214e266003615c206eb28ad38b2318e30fa84b9a57699fc49c285f7ce`) kaj
`mikerno-arm.iso` (SHA-256
`fd7db0eb423cc378dd24b5a0c52feb6c126c1bac369e08b5f1971f4749b61b09`). La du
ISO-oj estis konstruitaj el la puŝita kodo kaj praŝarĝitaj antaŭ la alŝuto:
ambaŭ presis `[MiKerno] Saluton, mi estas MiKerno v0.9.0!` kaj
`[ekrano] piksela fiksaĵo 1280x800, 32 bitoj/pikselo, tiparo 12x24; haketo
0xecf1f6dbe1421575`, sen `MALBONE`.

#### 2. Fazo 2 — efektivigita (0.9.1)

**Kompilaj asertoj en `libmikerno`.** La kontrakto pri grandezo fiksiĝis dum
la kompilado: `kapablo.rs` asertas `size_of::<Tenilo>() == 4` kaj
`align_of::<Tenilo>() == 4`, `lib.rs` asertas `ABI_VERSIO == 2`; `mesago.rs`
jam asertis `size_of::<Mesago>() == 96` (kun la devenoj de la kampoj). La
dokumento de `ABI_VERSIO` deklaras la froston: post 1.0 ajna nekongrua ŝanĝo
postulas `ABI_VERSIO = 3`.

**Unu-testoj.** Nova testa modulo `kernologiko::abi`
(`kernologiko/src/abi.rs`) legas la produktajn konstantojn:
`la_komuna_aranĝo_estas_fiksita` kontrolas `Tenilo` (4 bajtoj, aliniiĝo 4),
`Mesago` (96 bajtoj) kaj `ABI_VERSIO == 2`;
`la_dudek_numeroj_estas_unikaj_kaj_kontinuaj` ordigas la dudek `SYS_*`-valorojn
kaj komparas ilin kun `1..=20`, kio pruvas unikecon kaj kontinuecon sen fidi la
deklaran ordon. Entute 83 host-testoj (81 antaŭe).

**Referenca tabelo.** README §«Referenca tabelo de ABI 2» listigas la dudek
voknumerojn kun la konstantoj (`SYS_SENDI = 1` … `SYS_LANĜI = 20`), la kvar
argumentojn, la rezulton kaj la erar-kodojn, plus apartan tabelon de la dek du
erar-kodoj; `tools/dokumentaro.sh --kontroli` komparas la numerojn kun
`libmikerno::syscall` senŝanĝe. La semantiko de ĉiu voko restis netuŝita: la
ŝanĝo tuŝas nur la dokumentaron, la testojn kaj la kompilajn asertojn.

**Lokaj rezultoj (2026-11-24, versio 0.9.1).** `just kontroli` finiĝis sen
eraro: 83 host-testoj, `fmt`, tri `clippy`-vokoj (la laborloko, `mikerno` por
`aarch64-unknown-none`, kaj `horizonto`/`saluto` por la sama celo), la versia
kaj dokumentara kontroloj kaj `cargo build --workspace --release`.

**Nuba DI (2026-11-24).** La runo
[#45351799416](https://github.com/makoto-lernanto/mikerno/actions/runs/45351799416)
ĉe `8567b05` estis verda: 62 el 62 taskoj, inkluzive la tutan matricon
`kani-kontroli` (52 pruvoj), `miri-kontroli`, `permesiloj-kontroli` kaj la
ISO-konstruon.

**Eldono.** [`v0.9.1`](https://github.com/makoto-lernanto/mikerno/releases/tag/v0.9.1)
(etikedo ĉe `8567b05`) enhavas `mikerno.iso` (SHA-256
`1aa32e24d945e150ca43de24a1293c66d00b8fc31938bd9c0e476cda36e0562b`) kaj
`mikerno-arm.iso` (SHA-256
`9f67c0db6a8c00a748eedabcfd725f5af4e78b329c710498b7de50c9df4ab88d`). La du
ISO-oj estis konstruitaj el la puŝita kodo kaj praŝarĝitaj antaŭ la alŝuto:
ambaŭ presis `[MiKerno] Saluton, mi estas MiKerno v0.9.1!`, atingis la ŝelon
`Ligo 0.1 — objekta ŝelo de Horizonto · ABI 2` kaj finis per
`[kerno] fina stato: 7 mortintaj, 0 pretaj, 0 blokitaj` (1405 tikoj sur
`x86_64`, 1004 sur `arm64`), sen `MALBONE`.

#### 3. Fazo 3 — efektivigita (0.9.2)

**Pruvokatalogo.** La nova §3.1 listigas unu vicon por ĉiu `#[kani::proof]`:
la plenan DI-nomon (`Formala kontrolo per Kani (<pruvo>)`), la modulan
dosieron kaj la pruvatan invarianton. La historia resuma tabelo de M9 restas
kiel tiama stato. La katalogo estas inter la markiloj `pruvokatalogo: komenco`
kaj `pruvokatalogo: fino` (la HTML-komentaj krampoj estas en la fonto).

**Dokumentara kontrolo.** `tools/dokumentaro.sh --kontroli` nun legas tiujn
markilojn, kalkulas la vicojn kaj komparas ilin kun la nombro da
`#[kani::proof]`-atributoj en la spuritaj `*.rs`-dosieroj. La kontrolo
malakceptas mankantan aŭ malkongruan katalogon; la sistemvokaj kontroloj
restas senŝanĝaj.

**DI-revizio.** Ĉiuj DI-taskoj restis: `kontroli-kaj-konstrui`,
`miri-kontroli`, `permesiloj-kontroli`, `kani-pretigi`/`kani-kontroli`,
`paki-iso` kaj la kvin `qemu-kontroli`. Por eviti la nuligon, kiun malrapida
apt-spegulo kaŭzis en la antaŭa dokumenta runo, la limo de `qemu-kontroli`
kreskis de 15 al 30 minutoj; la ceteraj limoj kaj `fail-fast: false` restas.

**Lokaj rezultoj (2026-11-24, versio 0.9.2).** `just kontroli` finiĝis sen
eraro: 83 host-testoj, `fmt`, la tri `clippy`-vokoj, la versia kontrolo, la
dokumentara kontrolo (20 sistemvokoj kaj 52 pruvoj) kaj
`cargo build --workspace --release`. La du ISO-oj konstruitaj el la laborarbo
praŝarĝiĝis per `tools/kontroli-qemu.sh`: `x86_64` atingis la finan staton kun
1010 tikoj kaj `arm64` kun 1012, ambaŭ sen `MALBONE`.

**Nuba DI (2026-11-24).** La runo
[#45362171569](https://github.com/makoto-lernanto/mikerno/actions/runs/45362171569)
ĉe `53f591f` malsukcesis nur ĉe la instalado de Kani por unu pruvo: `curl`
ricevis HTTP 403 por la oficiala Kani-pakaĵo, do la pruvo mem ne ekrulis. Rerulo
de la malsukcesa tasko sukcesis ĉe ĉiuj paŝoj, inkluzive `Ruli unu pruvon`, kaj
la runo finiĝis kun 62 el 62 verdaj taskoj.

**Eldono.** [`v0.9.2`](https://github.com/makoto-lernanto/mikerno/releases/tag/v0.9.2)
(etikedo ĉe `53f591f`) enhavas `mikerno.iso` (SHA-256
`057fa57765e512273a331b97d02b4398702fa1b19e4a64f0a2c11037361d6cbd`) kaj
`mikerno-arm.iso` (SHA-256
`9d8d0ca4d0fa76529db68a83286a0510bb58b69951fdb1e4c4dd70e906522478`). La du
ISO-oj estis konstruitaj el la puŝita kodo kaj praŝarĝitaj antaŭ la alŝuto:
ambaŭ presis `[MiKerno] Saluton, mi estas MiKerno v0.9.2!`, atingis la ŝelon
`Ligo 0.1 — objekta ŝelo de Horizonto · ABI 2` kaj finis per
`[kerno] fina stato: 7 mortintaj, 0 pretaj, 0 blokitaj` (1009 tikoj sur
`x86_64`, 1023 sur `arm64`), sen `MALBONE`.

#### 4. Fazo 4 — eldonkandidato (0.9.3)

**Anonco kaj README.** `docs/ANONCO-1.0.md` nun reflektas la staton post M19
Fazo 3: 52 formalaj pruvoj, la publika eldono `v0.9.2` kaj la loka kandidato
`0.9.3`. `README.md` montras la saman kandidatan staton. La preta priskribo de
la kandidata eldono estas en `docs/ELDONO-0.9.3.md`.

**Loka pordego kaj ISO-oj.** `just kontroli` sukcesis: 83 host-testoj,
20 sistemvokoj kaj 52 katalogitaj pruvoj kongruas; formato, ĉiuj tri Clippy-
kontroloj kaj la tuta laborloka konstruo pasis. La puŝita DI
([run 45392220055](https://github.com/makoto-lernanto/mikerno/actions/runs/45392220055))
sukcesis kun 62 verdaj taskoj. `just iso` kaj `just iso-arm` rekonstruis
kandidatojn el la puŝita koda komitero `fda45d9`. La serialaj QEMU-praŝarĝoj
per `tools/kontroli-qemu.sh` sukcesis sen `MALBONE`:

La rekta PVH-praŝarĝo (`tools/run-qemu.sh release`) atingis la finan staton
post 1018 tikoj; la rekta arm64 `Image`-praŝarĝo
(`tools/run-qemu-arm.sh release`) atingis ĝin post 1013 tikoj. Ambaŭ same
sukcesis per `tools/kontroli-qemu.sh` sen `MALBONE`.

| ISO | SHA-256 (antaŭeldono) | Akceptaj linioj |
| --- | --- | --- |
| `mikerno.iso` (`x86_64`) | `41f79d17ee44206beb4fe7bcb05d8326fad4cf340821a70f5bad2f3e56c55a48` | `MiKerno v0.9.3`; `Ligo 0.1 — objekta ŝelo de Horizonto · ABI 2`; fina stato `7 mortintaj, 0 pretaj, 0 blokitaj; 1020 tikoj`; piksela haketo `0xecf1f6dbe1421575` |
| `mikerno-arm.iso` (`arm64`) | `eefab95b908d152adf51f772e35055c2749428b3ebfe2d9dab28b382cb2beccb` | `MiKerno v0.9.3`; `Ligo 0.1 — objekta ŝelo de Horizonto · ABI 2`; fina stato `7 mortintaj, 0 pretaj, 0 blokitaj; 1017 tikoj`; piksela haketo `0xecf1f6dbe1421575` |

**Stato de la akcepto.** La kandidataj ISO-oj estis rekonstruataj el puŝita,
DI-verda koda komitero kaj la haketoj supre kongruas kun la alŝotaj aktivaĵoj.
La `v0.9.3`-Eldono estas antaŭeldono por testado antaŭ `v1.0.0`; Fazo 5 restas
la fina, stabila publikigo.

---

### M20 — Aparata izolado (post 1.0)

**Celo.** Malhelpi, ke PCI-aparato legu, skribu aŭ interrompu ekster eksplicite
rajtigita DMA-mapado. M20 fermas la nunan breĉon de M17: la `virtio-blk`-vicoj
loĝas en kernaj kadroj kaj nun estas atingeblaj per la identeca mapo.

**Limo kaj subtenata platformo.** Ĉi tiu M20 kovras `x86_64`-PCI per Intel
VT-d (`DMAR`) kaj AMD-Vi (`IVRS`), kaj `arm64` per SMMUv3, kun `virtio-blk`
kiel unua produktiva DMA-konsumanto sur ambaŭ. PCI-enumerado devas identigi
segmenton, buson, aparaton kaj funkcion (SBDF), ne nur la unuan funkcion sur
buso 0. La nuna `arm64`-vojo uzas VirtIO-MMIO; ĝi ne estas protektata de la
QEMU `virt`-SMMU, kiu kovras la PCIe-topologion. M20 do aldonas Arm PCIe-
transporton por la testata `virtio-blk`-vojo. VirtIO-MMIO restas eksplicite
neizolita ĝis SMMU-subteno por tiu transporto estas pruvita, aŭ ĝis la
neizolita aparato estas forigita/malŝaltita en sekureca produktada agordo.
Arm MSI-readresado apartenas al GIC ITS, ne al SMMUv3. M20 ne rajtas esti
priskribita kiel izolado de aparatoj, kiuj ne estas ligitaj al la IOMMU.

**Sekureca regulo.** PCI Bus Mastering restas malŝaltita ĝis la aparato estas
identigita, ligita al izolita domajno kaj ĉiuj necesaj IOMMU-mapoj estas
instalitaj kaj malvalidigitaj. Mankanta, nekonata aŭ misa IOMMU-tabelo,
nekompleta kovro de aparato aŭ malsukcesa mapado signifas *fail closed*:
la aparato ne startas kaj Bus Mastering ne estas ŝaltita. Neniu nerekta
identa mapo, `passthrough`-domajno aŭ silenta IOMMU-bypass estas permesata.
Ĉiu aparato ricevas propran domajnon; nur eksplicite dividita memoro rajtas
esti mapita en pli ol unu domajnon.

#### Fazoj de efektivigo

1. **M20-A — minacmodelo, kapabloj kaj starta kontrakto**
   - Dokumentu la minacmodelon: malica aŭ fuŝa aparato povas fari arbitrajn
     DMA-petojn kaj MSI-ojn; la IOMMU devas limigi ilin sendepende de la
     kerna programaro post kiam Bus Mastering estas ŝaltita.
   - Difinu la komunan IOMMU-interfacon: malkovri unuojn, ligi SBDF al
     domajno, mapigi/malmapigi IOVA-intervalon, malvalidigi tradukojn, legi
     misfunkciojn kaj malŝalti aparaton. La interfaco ne ricevu krudajn
     uzantajn fizikajn adresojn.
   - Difinu startan staton por ĉiu aparato: `nefidata`, `izolita`, `aktiva`
     aŭ `malŝaltita`. Nekonata aparato restas `nefidata`; neniu vojo rajtas
     ŝalti busan regadon antaŭ la transiro al `izolita`.
   - Fiksu la arkitekturan limon supre: x86-64 PCI uzas VT-d aŭ AMD-Vi;
     `arm64` PCI uzas SMMUv3; Arm VirtIO-MMIO restas ekster la izolita
     konfiguracio ĝis ĝi mem estas pruvita aŭ malŝaltita.

   **Akcepto:** la dokumentita stato-diagramo kovras detekton, sukcesan
   mapadon, eraron, retiriĝon kaj IOMMU-foreston. Testo montras, ke ĉiu erara
   aŭ nekonata stato lasas Bus Mastering malŝaltita. Neniu efektiviga fazo
   komenciĝas antaŭ ol la SBDF/domajna posedmodelo kaj la fail-closed-regulo
   estas reviziitaj.

2. **M20-B — ACPI-tabeloj kaj PCI-identeco**
   - Akiru kaj validigu la ACPI-radikon per ĉiu subtenata x86-praŝarĝa vojo;
     analizu `DMAR` kaj `IVRS` sen dereferenci adreson antaŭ kontrolo de
     longo, alineigo, memora regiono kaj checksum.
   - Por `arm64`, analizu la FDT-nodon de PCIe ECAM kaj SMMUv3, inkluzive de
     `reg`, interrompoj, `#iommu-cells` kaj la PCI `iommu-map`-traduko de
     requester ID al Stream ID. Se UEFI/ACPI estas deklarita subtenata por
     M20, analizu ankaŭ `IORT`; ne supozu, ke la FDT kaj ACPI identigiloj
     kongruas sen kontrolo.
   - Analizu nur la bezonatajn strukturojn, sed kontrolu ĉiujn sublongojn,
     rezervitajn bitojn, tipajn grandecojn, SBDF-amplekson kaj IOMMU-MMIO-
     intervalojn. Nekonata struktura tipo estu sekure preterirebla laŭ la
     tabelkontrakto; nekonata kritika kapablo aŭ kontraŭdira aparato-skuopo
     rifuzu la koncernan aparaton.
   - Etendu PCI-enumeradon al ĉiuj subtenataj segmentoj/busoj kaj
     plurfunkciaj aparatoj per validigita ECAM/`MCFG`-regiono; se la
     efektivigo uzas la malnovan konfiguracian pordon, eksplicite limigu ĝian
     kovron al segmento 0. Konservu SBDF kaj la origina firmware-skuopo; ne
     kunfandu aparatojn laŭ vendor/device ID.
   - Apartigu purajn analizilojn de MMIO/IO-aliro, por ke malbonformaj
     tabeloj estu testeblaj kiel gastigaj unuotestoj.

   **Akcepto:** gastigaj testoj kovras validajn Intel `DMAR`, AMD `IVRS`,
   Arm FDT kaj, se en la subtena matrico, `IORT` ekzemplojn; checksum-
   malsukceson, tranĉitan kapon/eron, longan eron ekster la tabelo,
   misaliniigitan MMIO, duoblan aŭ kontraŭdiran SBDF/Stream-ID-skuopon,
   nekonatan tipon kaj maksimumajn limojn. Ĉiu misa enigo redonas eksplicitan
   eraron sen paniko, elira legado aŭ skribo. En QEMU la sama aparato estas
   identigita per la sama SBDF en la koncernaj BIOS/UEFI/FDT-startoj; mankanta
   aŭ nekongrua IOMMU-informo ne kaŭzas falsan sukceson.

3. **M20-C — Intel VT-d (DMAR)**
   - Inicializu nur validigitajn remap-unuojn; kontrolu registrajn kapablojn,
     adreslarĝon kaj subtenatajn paĝ-grandecojn antaŭ ol skribi al MMIO.
   - Kreu radikajn/kuntekstajn kaj duanivelajn paĝtabelojn el kernaj kadroj.
     Ĉiu PCI-funkcio komenciĝas en domajno de *deny all*; mapo aldonas nur
     eksplicitajn legajn/skribajn rajtojn.
   - Efektivigu korektan ordon de paĝtabelaj skriboj, `IOTLB`/kunteksta
     invalidigo, atendado de kompletigo kaj erara reakiro. Bus Mastering
     restas malŝaltita ĝis radiko, kunteksto, paĝtabelo kaj invalidigo estas
     kompletaj.
   - Ne subtenataj skaleblaj reĝimoj, PASID, ATS, superpaĝoj aŭ neklaraj
     firmware-reĝimoj estu rifuzitaj, ne supozitaj.

   **Akcepto:** QEMU `q35` kun
   `-device intel-iommu,pt=off,caching-mode=on,intremap=on,default-bus-bypass-iommu=off`
   kaj `virtio-blk-pci,iommu_platform=on` detektas `DMAR`, starigas la VT-d-on
   kaj atribuas `virtio-blk` al sia propra domajno.
   La kerna memortabelo montras, ke la aparato vidas nur la asignitajn IOVA-
   paĝojn; IOVA-ekstermapa legado/skribado produktas fault-recordon kun SBDF,
   IOVA kaj direkto. Ĉiu fiasko dum inicializo lasas la aparaton sen Bus
   Mastering kaj sen komenciĝo de la ŝoforo.

4. **M20-D — AMD-Vi (IVRS)**
   - Analizu IVRS-aparatajn enirojn kaj kapablojn; kreu device-table-erojn,
     domajnon, tradukajn paĝtabelojn, komandan kaj eventan protokolon laŭ la
     reala aparat-kapablo.
   - Uzu la saman fail-closed-DMA-interfacon kiel VT-d, sed konservu la
     arkitekture malsamajn barilojn, komandojn, kaŝmemorajn invalidigojn kaj
     fault-registradon malantaŭ la AMD-Vi-malantaŭo.
   - Ne falu reen al pastra reĝimo se IVRS ne kongruas, se la aparato ne
     estas kovrita aŭ se invalidigo ne finiĝas.

   **Akcepto:** QEMU `q35` kun
   `-device amd-iommu,pt=off,dma-remap=on,intremap=on` kaj
   `virtio-blk-pci,iommu_platform=on` malkovras `IVRS`, izolas `virtio-blk`
   kaj trapasas la samajn map/unmap kaj ekster-IOVA fault-testojn kiel VT-d.
   La gastigaj testoj kovras malbonformajn IVRS-erojn. Se la QEMU-versio ne
   efektive liveras la bezonatan tradukon aŭ fault-raporton, la Fazo ne estas
   akceptita per sola logmesaĝo; uzu kontrolitan testaparaton aŭ marku la
   blokilon eksplicite.

5. **M20-E — DMA-mapilo kaj `virtio-blk`**
   - Aldonu DMA-bufro-API-on kun posedata mapregistraĵo: aparato/domajno,
     IOVA, fizikaj kadroj, longo, direkto (`aparato legas`/`aparato skribas`)
     kaj vivciklo. Kontrolu superfluon, paĝlimojn, alineigon kaj la DMA-maskon
     de la aparato.
   - Mapu la virtio-priskribilan vicon, disponeblan/uzitan ringojn, petkapon,
     staton kaj datumojn antaŭ ol transdoni la priskribilojn. La aparato ricevu
     IOVA-ojn, neniam kernajn virtualajn aŭ fizikajn adresojn.
   - Konservu la paĝojn ĝis la aparato finas la peton. Malmapu post kompletigo,
     unue ĉesigante aŭ drenante la aparaton; ne liberigu aŭ reuzu kadron dum
     DMA ankoraŭ povas okazi. Kontrolu postulatajn kaŝmemorajn/barilajn
     operaciojn, eĉ se la QEMU-gasto uzas koheran RAM-on.
   - Malsukcesa mapo aŭ mallongigita DMA-bufro devas ĉesigi la peton antaŭ
     aparato-sciigo. Neniu sinkrona polling-loop rajtas kaŝi IOMMU-faulton aŭ
     atendi sen limo.

   **Akcepto:** sub VT-d kaj AMD-Vi, la ekzistanta `virtio-blk`-memprovo
   legas la atendatajn 64 sektorojn, kongruas kun la historia FNV-1a-haketo,
   skribas/relegas/restarigas la provan sektoron, kaj ne generas IOMMU-faulton.
   Diagnostika provo konfirmas, ke ĉiuj priskribilaj kaj datumaj adresoj estas
   IOVA-oj ene de la aparato-domajno kaj ke la kadroj ne estas liberigitaj
   antaŭ kompletigo. Nul-longa peto, tro granda peto, map-eraro kaj aparato-
   tempolimo redonas eraron kaj lasas la alokilon sen kadro-liko.

6. **M20-F — x86-interrompa readresado**
   - VT-d kaj AMD-Vi devas malkovri ĉu interrompa readresado estas subtenata
     kaj inicializi ĝin antaŭ ol PCI-aparato rajtas generi MSI/MSI-X.
   - Mapu ĉiun permesitan interrompan fonton al la ĝusta celo kaj vektoro;
     nekonata requester ID, nevalidaj MSI-adresoj kaj nesubtenata readresada
     reĝimo estu rifuzitaj. La aparato ne rajtas elekti arbitran CPU aŭ
     vektoron.
   - La unua M20-akcepto ne bezonas SMP: la nuna ununura CPU estas la sola
     permesita celo. La kontrakto tamen ne fiksu la aparatan tabelon tiel, ke
     M21 ne povos aldoni CPU-celojn.

   **Akcepto:** QEMU VT-d kaj AMD-Vi-profiloj ŝaltas la readresadan kapablon
   eksplicite. Testaparato sendas permesitan MSI kaj ĝi atingas nur la
   asignitan vektoron; nekovrita requester ID aŭ ŝanĝita MSI-celo estas
   blokita kaj registrita, sen vektora misdirekto aŭ silenta perdo. Se la
   QEMU-modelo ne povas generi la negativan scenaron, la efektivigo havas
   testan backend-on, kiu ekzercas la saman produktan validigan kodon, kaj la
   limigo estas registrita; tio ne anstataŭas la devigan QEMU pozitivan
   end-to-end-teston.

7. **M20-G — Arm SMMUv3 por PCIe-DMA**
   - Inicializu SMMUv3 laŭ ĝiaj legitaj kapabloj: traduka adreso-larĝo,
     paĝgrandecoj, Stream Table, Command Queue, Event Queue kaj tutmondaj
     kontrolaj/fault-registroj. Rifuzu nekongruajn aŭ nesubtenatajn reĝimojn;
     ne agordu aparaton al bypass.
   - Kreu apartan Stream Table Entry kaj tradukan domajnon por ĉiu PCI-funkcio.
     La `iommu-map`/`IORT`-rezulto ligu la PCI requester ID-on al la ĝusta
     Stream ID; nekonata aŭ duobla Stream ID restu blokita.
   - Komencu per unu eksplicita traduka stadio (SMMU S1 aŭ S2, elektita kaj
     dokumentita laŭ la disponebla QEMU/arkitektura subteno). La IOVA-spaco
     estu deny-all ĝis DMA-mapilo instalas la postulatajn paĝojn. Publikigu
     ŝanĝojn nur post la postulataj bariloj, komandoj kaj `CMD_SYNC`-konfirmo.
   - La SMMU fault-pado registru Event Queue-erojn sen fidi la nevalidan
     IOVA-on, malŝaltu aŭ izolu la kulpan aparaton kaj ne haltigu aliajn
     aparatojn.

   **Akcepto:** QEMU `virt` kun `iommu=smmuv3,default-bus-bypass-iommu=off`,
   GICv3 kaj PCIe donas FDT/ACPI priskribon kongruan kun la komencigita SMMU.
   La Arm `virtio-blk-pci` estas en sia propra Stream Table/domain; permesita
   DMA sukcesas, ekster-IOVA aliro produktas Event Queue-eraron kun Stream ID,
   IOVA kaj direkto, kaj fremda/gardmemoro restas senŝanĝa. La provo kontrolas
   per SMMU-statuso kaj negativa DMA-testo, ke la aparato ne uzas bypass.

8. **M20-H — Arm PCIe kaj `virtio-blk`-DMA**
   - Aldonu al `arm64` PCIe ECAM-detekton kaj validigitan SBDF-enumeradon
     uzante la platformajn `reg`, `ranges` kaj `bus-range`-informojn. Ne uzu
     x86 `0xCF8/0xCFC`-pordojn en la Arm-malantaŭo.
   - Aldonu la PCI-modernan VirtIO-transporton sur Arm aŭ ekstraktu la
     arkitektur-neŭtralan parton de la ekzistanta transporto. Negocu
     `VIRTIO_F_ACCESS_PLATFORM`; se la aparato ne akceptas ĝin, la ŝoforo
     malsukcesu fermite kaj ne startigu DMA.
   - La `virtio-blk`-priskribiloj, ringoj kaj datumaj adresoj estu IOVA-oj
     redonitaj de la komuna DMA-mapilo. La ekzistanta VirtIO-MMIO-vojo ne
     rajtas esti elektita kiel silenta rezervo sub M20.

   **Akcepto:** la Arm `Image`-praŝarĝa vojo kun QEMU `virt` kaj SMMUv3
   identigas la PCI-aparaton, pruvas la negocon de `ACCESS_PLATFORM`, kaj
   plenumas la saman 64-sektoran FNV-haketon kaj skribo/restarigo-teston kiel
   x86-64. Ĉiuj priskribilaj kaj datumaj adresoj estas validigitaj kiel IOVA;
   aparato sen `ACCESS_PLATFORM`, sen Stream ID aŭ sen IOMMU-mapo estas
   rifuzita antaŭ ol Bus Mastering.

9. **M20-I — Arm MSI per GIC ITS**
   - Traktu MSI-remapadon aparte de DMA-remapado: SMMUv3 tradukas DMA, dum
     GIC ITS tradukas MSI-identigilojn al permesitaj interrupt ID-oj kaj
     CPU-celoj.
   - Aldonu GICv3/ITS-inicialigon kaj la aparatan MSI-allokadon nur post kiam
     la firmware-priskribo (FDT aŭ subtenata `IORT`/GIC-tabelo) estas
     validigita. Asociu MSI-erojn kun la ĝusta PCI requester ID kaj ne permesu
     al aparato mem elekti arbitran interrupt ID-on.
   - Se ITS ne estas disponebla, uzu nur eksplicite subtenatan kaj validigitan
     INTx-vojon; alie ne startigu la PCI-aparaton. Ne konfuzu GICv2m, ITS kaj
     SMMUv3-on.

   **Akcepto:** QEMU `virt` kun GICv3/ITS liveras MSI al la asignita vektoro
   kaj neniu alia; nekonata requester ID aŭ nevalida MSI-identigilo estas
   blokita kaj registrita. Se la testata aparato uzas INTx, dokumentu kaj
   testu tiun limigitan vojon aparte; ĝi ne anstataŭas MSI/ITS-akcepton. Sen
   ITS aŭ validigita INTx subteno, Bus Mastering restas malŝaltita.

10. **M20-J — ataka testaro, DI kaj dokumentado**
   - Aldonu testaparaton/provŝoforon (preferinde QEMU `edu`) por peti DMA al
     gardpaĝo kaj al memoro de alia domajno; la provo ne rajtas ŝanĝi la
     gardilon aŭ alian aparaton.
   - Aldonu fault-logon kun IOMMU-unuo, SBDF, IOVA, operacia direkto kaj
     domajno. Fault-pado devas esti limigita kaj sekura: ĝi ne faru DMA-
     paĝtabelan dereferencon laŭ la nefidata IOVA.
   - Aldonu QEMU-profilojn al la ekzistanta lanĉilo/DI sen malfortigi la
     nunajn sen-IOMMU-smokajn testojn. La sen-IOMMU-profilo devas konfirmi
     eksplicitan rifuzon de PCI Bus Mastering, ne preterlasi la kontrolon.
   - Dokumentu subtenatajn unuojn, firmware-postulojn, fail-closed-konduton
     kaj la neizolitan Arm VirtIO-MMIO-vojon. Produktada agordo aŭ malŝaltu
     tiun vojon aŭ klare marku, ke ĝi ne provizas aparatan izoladon.

   **Akcepto:** la QEMU-ataka provo ricevas raportitan IOMMU-faulton pro la
   malpermesita DMA, la gardilo kaj fremda memoro restas bit-post-bite
   senŝanĝaj, kaj la kerno/alia procezo daŭre funkcias. Ripetu almenaŭ 1 000
   map-/DMA-/malmap-ciklojn sen kadro-liko, duobla liberigo aŭ malĝusta
   IOVA-reuzo. La DI-matrico devas aparte ruli:
   - x86-64 `q35` + Intel VT-d;
   - x86-64 `q35` + AMD-Vi;
   - x86-64 sen IOMMU, kie PCI Bus Mastering restas malŝaltita;
   - la ekzistantajn x86 BIOS/UEFI kaj Arm `Image`/UEFI-bazajn testojn, por
     pruvi, ke la novaj ACPI/FDT/IOMMU-padoj ne rompis la praŝarĝajn vojojn.
   - Arm `virt` + SMMUv3 + PCIe `virtio-blk` + `ACCESS_PLATFORM`; la baza
     MMIO-vojo estas aparta kaj devas esti rifuzita aŭ klare deklarita
     neizolita en la sekureca profilo.
   `fmt`, Clippy, host-testoj, Miri, Kani kaj la tuta QEMU-matrico estas verdaj.

#### Evitendaj eraroj kaj sekurecaj reguloj

- **Neniu pastra defaŭlto.** QEMU Intel-IOMMU havas pastrajn opciojn; testoj
  devas malŝalti ilin (`pt=off`) kaj ligi la aparaton al traduka domajno.
  Kontrolu ankaŭ la defaŭltan root-bus-bypass-agordon; nur aldoni la IOMMU-
  aparaton al QEMU ne pruvas, ke DMA estas izolita.
- **Ne konfuzu CPU-adreson kun IOVA.** Aparataj priskribiloj enhavu la IOVA
  redonitan de la DMA-mapilo. Identeca mapo de CPU aŭ la fizika adreso de
  `Kadro` ne estas akceptebla anstataŭaĵo.
- **Neniu Bus Mastering antaŭ izolo.** Agordi PCI Command Register antaŭ ol
  domajno kaj mapoj estas pretaj kreas malferman DMA-fenestron dum starto.
- **Neniu liberigo dum DMA.** Unue malŝaltu/elĉerpu la vicon, atendu la
  kompletigon, malmapu kaj malvalidigu IOTLB-on, poste liberigu la kadrojn.
- **Kontrolu firmware-datumojn kiel nefidatajn.** ACPI-adresoj, tabel-longo,
  SBDF-skuopoj kaj register capabilities ne estas aŭtomate validaj nur ĉar
  ili venas de firmware.
- **Neniu kaŝita arm64-aserto.** La nuna MMIO-virtio sur `arm64` ankoraŭ DMA-
  atingas memoron sen SMMUv3. M20-lanĉa mesaĝo kaj dokumentaro devas diri tion
  eksplicite.
- **Ne nomu parser-teston aparata pruvo.** Gastigaj unuotestoj pruvas
  analizadon; ili ne pruvas paĝtabelojn, IOTLB-invalidigon, Bus Mastering aŭ
  realan IOMMU-faulton.

**Ĝenerala kompletigkriterio.** M20 estas plenumita nur kiam M20-A ĝis M20-J
estas akceptitaj por Intel VT-d, AMD-Vi kaj Arm SMMUv3; PCI `virtio-blk`
uzas nur DMA-mapilon kaj validigitan domajnon sur ambaŭ arkitekturoj; la
negativaj DMA/MSI-provoj ne povas atingi fremdan memoron aŭ vektoron; aparatoj
sen traduko restas sen Bus Mastering; kaj la deviga DI estas verda. La akcepto
ne kovras la nunan Arm VirtIO-MMIO-vojon krom se ĝi estas malŝaltita aŭ havas
apartan pruvitan SMMU-mapon. Neniu dokumento aŭ eldono rajtas aserti pli vastan
aparatan izoladon ol la efektive provita aparato/transporto/firmvara kombinaĵo.

#### M20-A — efektivigita (0.10.0)

**Kontrakto.** [`APARATA-IZOLADO.md`](APARATA-IZOLADO.md) fiksas la
minacmodelon, la komunan `Iommu`-interfacon, la SBDF/domajnan posedmodelon kaj
la fail-closed-statojn `nefidata`, `izolita`, `aktiva` kaj `malŝaltita` kun la
transiroj por detekto, mapado, eraro, retiriĝo kaj IOMMU-foresto. La interfaco
ne ricevas uzantajn fizikajn adresojn; `mapigi` akceptas nur IOVA-ojn kaj
kernajn kadrojn. La arkitektura limo restas fiksita: VT-d aŭ AMD-Vi por
`x86_64`-PCI, SMMUv3 por `arm64`-PCI, kaj VirtIO-MMIO eksplicite neizolita.

**Efektivigo.** `kernologiko::aparata_izolado` enhavas la purajn tipojn
(`Sbdf`, `DomajnoId`, `Iova`, `MapoPermesoj`, `Misfunkcio`, `Unuo`), la
`Iommu`-interfacon kaj la stato-maŝinon `Aparato`; `busa_regado()` deriviĝas
nur el la stato, do aparta flago ne povas ŝalti ĝin. La kerno mem ankoraŭ ne
uzas la modulon; la unua produktiva konsumanto venas en M20-E.

**Testoj.** Dek novaj gastigantaj unuotestoj (93 entute) pruvas, ke nekonata
aparato restas `nefidata` kaj sen busa regado, ke nur `izolita`/`aktiva`
rajtas ĝin, kaj ke ĉiu erara aŭ nekonata stato — detekta aŭ mapada eraro,
retiriĝo, IOMMU-foresto, malfrua `starti`, refoja izolo — lasas ĝin
malŝaltita. Pliaj testoj kovras la SBDF-kampojn, la requester-ID-valoron kaj
la IOVA-aliniiĝon. Ĉi tiuj testoj ne pruvas aparatan konduton; tion faros la
fazoj B–J.

**Lokaj rezultoj (2026-12-01, versio 0.10.0).** `just kontroli` finiĝis sen
eraro: 93 host-testoj, `fmt`, la tri `clippy`-vokoj, la versia kaj dokumentara
kontroloj (20 sistemvokoj, 52 pruvoj) kaj `cargo build --workspace --release`.
La du ISO-oj konstruitaj el la puŝita komito `9025e4a` praŝarĝiĝis per
`tools/kontroli-qemu.sh`: ambaŭ presis
`[MiKerno] Saluton, mi estas MiKerno v0.10.0!`, atingis
`Ligo 0.1 — objekta ŝelo de Horizonto · ABI 2` kaj finis per
`[kerno] fina stato: 7 mortintaj, 0 pretaj, 0 blokitaj` (1029 tikoj sur
`x86_64`, 1010 sur `arm64`), sen `MALBONE`.

**Nuba DI (2026-12-01).** La runo
[46600842879](https://github.com/makoto-lernanto/mikerno/actions/runs/46600842879) pri
la koda komito `9025e4a` sukcesis en ĉiuj 62 taskoj: `kontroli-kaj-konstrui`,
`permesiloj-kontroli`, `miri-kontroli`, la matrico `kani-kontroli` (52
pruvoj) kaj la ISO-pakado kun la kvin QEMU-kontroloj. La sekva dokumenta
komito `444b004` ankaŭ havis verdan runon
([46601911988](https://github.com/makoto-lernanto/mikerno/actions/runs/46601911988),
62 el 62).

**Eldono.** [`v0.10.0`](https://github.com/makoto-lernanto/mikerno/releases/tag/v0.10.0)
(etikedo ĉe `9025e4a`) enhavas `mikerno.iso` (SHA-256
`68d6eab218f2483be21389fed1def9825b7aec336d468fe895cd2c54cb023f0b`) kaj
`mikerno-arm.iso` (SHA-256
`325636d453b61fe8fe9a46e41b869262b5c89d1c7c0f5a7f9163105e57a914f3`). La du
ISO-oj estis konstruitaj el la puŝita kodo kaj praŝarĝitaj antaŭ la alŝuto:
ambaŭ presis `[MiKerno] Saluton, mi estas MiKerno v0.10.0!`, atingis la ŝelon
`Ligo 0.1 — objekta ŝelo de Horizonto · ABI 2` kaj finis per
`[kerno] fina stato: 7 mortintaj, 0 pretaj, 0 blokitaj` (1029 tikoj sur
`x86_64`, 1010 sur `arm64`), sen `MALBONE`.

---

#### M20-B — efektivigita (0.10.1)

**Efektivigo.** La komunaj, MMIO-sendependaj analiziloj en
`kernologiko::aparata_izolado` validigas ACPI-RSDP/RSDT/XSDT-kontrolsumojn kaj
adresojn, MCFG-regionojn, DMAR-remap-unuojn kaj aparato-skuopojn, kaj IVRS
IVHD/IVMD-strukturojn. Ili kontrolas longecon, limojn, rezervitajn kampojn,
adresajn superfluojn kaj duoblaĵojn; la nesubtenata IVHD-tipo `0x40` estas
rifuzata, ne raportata kiel validigita. La FDT-analizilo kontrolas PCIe-ECAM,
SMMUv3-registron/interrompojn, phandle-ojn kaj la requester-ID-al-Stream-ID-
mapon, inkluzive de interkovroj kaj limoj.

Sur `x86_64`, PVH transdonas RSDP-on kaj Multiboot2 tipoj 14/15 transdonas la
malnovan/novan ACPI-strukturon; legado okazas nur el kontrolitaj, rezervitaj
fizikaj regionoj sub 4 GiB. La PCI-enketo iras tra ĉiuj busoj kaj
multfunkciaj funkcioj, sed la ekzistanta `0xCF8/0xCFC`-vojo eksplicite restas
limigita al segmento 0. Sur `arm64`, FDT-donita ECAM estas mapita kiel Device
memoro antaŭ legado; la enumerilo raportas SBDF kaj la mapitan Stream ID.
Neniu vojo ŝaltas busan regadon laŭ sola malkovro, kaj M20-B ne asertas
funkciantan DMA-izoladon. Nativa arm64-UEFI/ACPI/IORT ne estas subtenata.

**Testoj kaj loka kontrolo.** `just kontroli` trapasis kun 104 gastigantaj
testoj, formato, ĉiuj tri Clippy-kontroloj kaj la tuta workspace-konstruo.
La parser-testoj inkluzivas kontrolsumajn kaj longajn erarojn, IVRS/DMAR
variantojn, MCFG-regionajn interkovrojn/kapaciton, misformitan FDT, RID/SID-
interkovrojn kaj troajn mapojn. Kani ne estis lanĉita loke laŭ la deponeja
regulo.

**QEMU.** PVH, x86 BIOS-ISO kaj x86 UEFI-ISO praŝarĝiĝis; BIOS kaj UEFI
raportis la saman virtio-blk-identon `0000:00:04.0`, kaj la mankanta IOMMU-
informo estis raportita kiel nevalidigita. QEMU `q35` kun `intel-iommu`
raportis validigitajn MCFG/DMAR-strukturojn kaj `virtio-blk` ĉe
`0000:00:03.0`. Arm64 FDT kun SMMUv3 kaj moderna PCI `virtio-blk` raportis
`0000:00:02.0`, RID `0x10` → SID `0x10`; la norma arm64-UEFI-ISO praŝarĝiĝis,
sed ĝia firmvara FDT ne enhavis PCI-ECAM-aparaton, do ĝi ne estas pruvo pri tiu
PCI-enketo. Ĉi tiuj estas malkovro- kaj identecaj provoj, ne DMA-izoladaj
provoj.

**Eldono kaj DI.** La runo
[50593128234](https://github.com/makoto-lernanto/mikerno/actions/runs/50593128234)
ĉe la puŝita komito `335e754` enhavis 62 verdajn taskojn: `kontroli-kaj-konstrui`,
`miri-kontroli`, `permesiloj-kontroli`, `kani-pretigi`, la tutan matricon
`kani-kontroli`, `paki-iso` kaj la kvin `qemu-kontroli`-taskojn. La 0.10.1
ISO-oj estis konstruitaj el tiu komito per `just iso` kaj `just iso-arm`, kaj
ambaŭ praŝarĝiĝis sen `MALBONE` per `tools/kontroli-qemu.sh` (1004 tikoj sur
`x86_64`, 1018 sur `arm64`), kun la sama piksela haketo `0xecf1f6dbe1421575`.
La Eldono [`v0.10.1`](https://github.com/makoto-lernanto/mikerno/releases/tag/v0.10.1)
estas la plej nova, montras al `335e754`, inkluzivas ankaŭ la jam en `main`-ajn
ABI 3-ŝanĝojn (K1–K3, K8; `ABI_VERSIO = 3`) kaj enhavas ambaŭ ISO-ojn:

| Dosiero | SHA-256 |
| --- | --- |
| `mikerno.iso` | `3969e9140588e351ee27a2c0a9fbe140ca4065f0a404774c3e4265d2a7eabbdf` |
| `mikerno-arm.iso` | `2103d2b0eecf5a86b0c0b160691ad85a3473171501c5f1c9a235915b79c76d1c` |

M20-C ne estas komencita.

---

### M21 — SMP, afineco kaj IPI (post 1.0)

**Celo.** Transformi la nunan unuprocesoran kernon en kernon, kiu sekure
ekfunkciigas kaj uzas plurajn procesorojn samtempe. Ĉiu nova vojo devas
konservi la izoladon de procezoj kaj la ekzistantajn ABI-ojn sur `x86_64` kaj
`arm64`.

**Limo.** La deviga minimumo estas du aktivaj procesoroj sur ambaŭ arkitekturoj.
La statikaj limoj de fadenoj, procezoj kaj kapabloj povas resti en M21, sed ilia
alirego devas esti SMP-sekura kaj plena tabelo devas redoni la ekzistantan
eraron, ne korupti staton. NUMA, varma aldono/forigo de CPU, dinamika
balancado, `fork`, IOMMU kaj aparato-specifa DMA-izolado ne estas parto de M21.
M20 restas aparta.

#### Fazoj de efektivigo

1. **M21-A — kontrakto kaj inventaro**
   - Difinu stabilan kernan CPU-identigilon, aparatan identigilon, statojn
     `ŝaltita`/`reta`/`haltigita`, maksimuman nombron kaj la konduton kiam la
     maŝino petas pli da CPU-oj ol la kerno subtenas.
   - Inventaru ĉiun tutmondan `Kunhavigita<T>`, `static mut`, aparatan vicon,
     planistan tabelon kaj memor-strukturon. Por ĉiu registru la posedanton,
     la ŝlosilon kaj ĉu la aliro povas okazi en interrompa kunteksto.
   - Fiksu ŝlos-ordon kaj la regulojn pri interrompoj, atomaĵoj, blokado kaj
     kuntekstŝanĝo antaŭ ol lanĉi AP-ojn.

2. **M21-B — po-CPU stato kaj startigo**
   - Aldonu po-CPU-datumojn: CPU-ID, stato, nuna fadeno/procezo, ripoza fadeno,
     kernaj kaj interrompaj stakoj, temporizilo kaj statistiko.
   - `x86_64`: malkovru CPU-ID-ojn per la firmvara topologio (ACPI MADT kiam
     disponebla); startigu AP-ojn per la loka APIC kaj dediĉita starta
     trampolino. Ĉiu AP starigu sian GDT/TSS, stakon, lokan APIC-on kaj
     temporizilon antaŭ ol ĝi eniras la planiston.
   - `arm64`: startigu sekundarajn CPU-ojn per PSCI `CPU_ON`; starigu po-CPU
     stakon, GIC-procesoran interfacon kaj ĝeneralan temporizilon antaŭ ol
     ebligi interrompojn.
   - Startigu AP-ojn nur post kiam la kernaj adres-spacoj, alokilo, ŝlosoj kaj
     po-CPU-datumoj estas pretaj. Komence la AP-oj restu en ripoza buklo; ne
     ebligu uzantajn procezojn antaŭ M21-D.

3. **M21-C — SMP-sekuraj ŝlosoj kaj tutmonda stato**
   - Anstataŭigu la unuprocesoran sekurecan argumenton de
     `Kunhavigita<T>` per eksplicita ŝlosila abstraktaĵo. La minimuma
     ŝloso estas akir-/liber-atoma spinŝloso kun `Acquire`/`Release` memordoj
     kaj gardilo, kiu konservas kaj restarigas la antaŭan interrompan staton.
   - Malŝaltu lokajn interrompojn antaŭ ol provi akiri ŝloson, kiun interrompa
     traktilo povas uzi; restarigu ilin nur post liberigo. La ŝlosilo mem
     protektas kontraŭ alia CPU — interromp-malŝalto sola ne plu estas
     sekureca mekanismo.
   - Migrigu la kadro-alokilon, paĝtabelojn, procesan kaj kapablan tabelojn,
     finpunktojn, planistan staton, interrompajn traktilojn, konservadon,
     ekranon kaj kernajn elirbufrojn. Ĉiu aliro devas iri tra la sama
     eksplicita ŝlosilo aŭ esti nedisputeble CPU-loka/atomika.
   - Dokumentu ŝlos-ordon; ŝlosu kaj liberigu mallonge. Neniu kerno rajtas
     dormi, blokiĝi, cedi, ŝanĝi kuntekston aŭ atendi alian CPU-on dum ĝi
     tenas ŝloson. Neniu IPI-traktilo rajtas akiri ŝloson, kiun la sendinta CPU
     povas teni atendante la IPI-konfirmon.

4. **M21-D — IPI, TLB kaj planado**
   - Aldonu arkitekturajn IPI-operaciojn por almenaŭ: peti replanadon, veki
     CPU-on, nuligi TLB-erojn en alia CPU kaj haltigi ĉiujn CPU-ojn dum fatala
     kerna paniko.
   - Ĉiu adresspaco spuru la CPU-ojn, kiuj povas ruli ĝin. Paĝmapa ŝanĝo,
     `exec`, malmapo aŭ detruo devas nuligi la koncernajn TLB-erojn loke kaj
     malproksime. Ne liberigu kadron aŭ reuzu la adresspacon ĝis ĉiuj trafitaj
     CPU-oj konfirmis la nuligon.
   - La planisto konservu apartan nunan fadenon kaj ripozan fadenon por ĉiu
     CPU. Unue simpla tutmonda preta vico sub ŝloso estas akceptebla; ĉiu
     fadeno tamen devas esti elektita maksimume de unu CPU samtempe.
   - Efektivigu afinecon: fiksita fadeno ruliĝas nur sur permesita CPU; ŝanĝo
     de afineco ne rajtas migri fadenon dum ĝi ankoraŭ ruliĝas. La temporizilo
     de ĉiu CPU rajtas peti lokan aŭ foran replanadon sen korupti la vicon.
     Po-CPU-veturaj kaj plenumtikaj nombroj ne estu ĝisdatigataj kvazaŭ ili
     estus unu sola nuna CPU.

5. **M21-E — interrompoj, aparatoj kaj fiaskoj**
   - Difinu, kiuj interrompoj estas lokaj kaj kiuj komunaj. Aparat-vicoj kaj
     kompletigaj sciigoj, inkluzive de la ekzistanta `virtio-blk`-vojo, devas
     esti ŝlositaj aŭ posedataj de unu CPU laŭ eksplicita protokolo.
   - La uzanta proceza escepto mortigu nur la kulpan procezon. Kerna paniko
     elsendu haltigan IPI kaj atendu limigitan tempon; ne atendu senfine
     CPU-on, kiu jam paneis.
   - Seria kaj frambufa eligo ne rajtas interplekti nek reenirigi ŝlositan
     interrompan traktilon. Preferu mallongajn per-CPU-bufrojn kaj kunfanditan
     eligon en ripoza kunteksto.

#### Evitendaj eraroj kaj sekurecaj reguloj

- **Ne** traktu `cli`/`DAIF`-maskadon kiel inter-CPU-ŝloson. Ĝi maskas nur la
  lokan CPU-on.
- **Ne** startigu sekundaran CPU-on antaŭ ol ĝiaj stakoj, po-CPU-datumoj,
  paĝtabeloj kaj ŝlosoj estas validaj; AP ne rajtas uzi nekomencigitan
  tutmondan staton.
- **Ne** atendu IPI-konfirmon tenante ŝloson, kiun la IPI-traktilo bezonas.
  Tio estas rekte mem-blokada deadlock.
- **Ne** liberigu paĝkadron tuj post `invlpg`/loka `TLBI`; unue atendu la
  konfirmojn de ĉiuj CPU-oj, kiuj povis konservi la mapon.
- **Ne** permesu samtempan planadon de unu fadeno, duoblan forigon de sama
  preta-vica ero aŭ duoblan liberigon de sama kadro. Ĉiu statoŝanĝo devas havi
  klaran posedanton kaj atoman transiron.
- **Ne** tenu tutmondan ŝloson dum kopiado de uzantmemoro, aparato-I/O,
  blokado aŭ longa eligo. Kontrolu montrilojn kaj preparu datumojn ekster la
  kritika sekcio kiam tio estas sekura.
- **Ne** kaŝu nesubtenatan CPU-topologion per silenta redukto aŭ falsa
  sukcesa mesaĝo. Raportu la nombron de detektitaj, subtenataj kaj aktivigitaj
  CPU-oj.
- Kani povas pruvi limigitajn stat-transirojn kaj tabel-invariantojn; ĝi ne
  anstataŭas QEMU-teston de realaj samtempaj CPU-oj, IPI-oj aŭ TLB-konfirmoj.

#### Striktaj akceptkriterioj

Ĉiuj kriterioj estas devigaj por M21:

1. **Du arkitekturoj.** QEMU startas kun almenaŭ du CPU-oj en `x86_64` kaj
   `arm64`. La kerno raportas detektitajn, subtenatajn kaj aktivajn CPU-ojn;
   la atendata nombro estas aktiva, la CPU-ID-oj estas unikaj, kaj nekonata aŭ
   tro granda topologio malsukcesas eksplicite.
2. **Ĉiu CPU efektive laboras.** Fadenoj fiksitaj al CPU 0 kaj CPU 1 ambaŭ
   progresas; po-CPU-tikoj kreskas ĉe ambaŭ. La provo kontrolas la aparatan
   CPU-ID-on dum rulado, ne nur la nombron de planistaj elektoj.
3. **Neniu duobla rulado.** La sama fadeno neniam estas `Kuranta` sur du
   CPU-oj. Afinecaj provoj konfirmas, ke ĝi neniam ruliĝas ekster sia aro;
   ŝanĝo de afineco dum rulado efikas nur post sekura replanado.
4. **Ŝlosila streĉprovo.** Almenaŭ du fadenoj sur apartaj CPU-oj faras po
   100 000 pliigojn de komuna ŝlosita nombrilo. La fina valoro estas ekzakte
   200 000; neniu deadlock aŭ perdita laboro okazas en 100 ripetoj.
5. **IPI.** Replanada, vekiga kaj haltiga IPI atingas la celan CPU-on kaj
   ricevas konfirmon. La testoj havas limdaton de 1 sekundo da QEMU-gastotempo;
   perdita aŭ malfrua IPI malsukcesigas la teston, ne estas ignorata.
6. **TLB-forigo.** CPU 1 legas mapitan paĝon; CPU 0 ŝanĝas aŭ forigas la mapon.
   Post la konfirmo de fora TLB-nuligo, CPU 1 ne povas legi la malnovan
   kadron. La kadro ne estas reuzata antaŭ la konfirmo; ripetu tion almenaŭ
   1 000 fojojn en ambaŭ arkitekturoj.
7. **Memora kaj proceza purigo.** Ripetu kreadon, mapadon, revokon kaj
   detruon de procezoj almenaŭ 1 000 fojojn samtempe sur ambaŭ CPU-oj.
   Neniu kadro aŭ kapablo estas duoble liberigita; post fino la liberaj
   kadroj egalas al la antaŭa nombro, escepte de eksplicite konstantaj
   rezervoj.
8. **Fiaska izolado.** Ring 3-escepto mortigas nur la kulpan procezon kaj
   liberigas ĝiajn rimedojn. Fatala Ring 0-provo haltigas la aliajn CPU-ojn
   aŭ raportas limtempan fiaskon; neniu kerno daŭre uzas koruptitan staton.
9. **Pordego.** Formato, Clippy, host-testoj, Miri, Kani kaj la plena QEMU-
   matrico estas verdaj. Ĉiu pruvo ligas konkretan SMP-invarianto al sia
   testnomo; unuopa starto sur unu CPU ne sufiĉas por marki M21 plenumita.

**Rilato al M22.** M22 (ABI 3) estas efektivigita en 0.10.1 sur la nuna
unuprocesora kerno. La kunhavaj mapadoj, malmapadoj, revokoj kaj la frambufa
stato (`mapanto`/`mapita`) tamen ne estas SMP-sekuraj: antaŭ ol M21
lanĉas du CPU-ojn, tiuj vojoj devas fariĝi SMP-sekuraj aŭ resti ligitaj al unu
CPU. Silenta SMP-ne-sekura sukcesvojo ne estas permesata.

---

### M22 — ABI 3: kunhava memoro, frambufa kapablo kaj resursoj

**Celo.** Aldoni la kromkontrakton ABI 3 por K1 (kunhava memoro), K2
(frambufa kapablo), K3 (Ring 3-paneo) kaj K8 (resursoj), sen ŝanĝi la
frostigitajn vokojn `1`–`20` de ABI 2.

**Efektivigo (0.10.1).** La kontrakto estas en
[ABI-3-K1-K2.md](ABI-3-K1-K2.md) kaj efektivigita per `66d4e32` («ABI 3:
kompletigi K1, K2, K3 kaj K8»); `b910826` («ABI 3: ripari DI-fiaskojn»)
sekvis, kaj `399149b` registris la Eldonon `v0.10.1`, kiu enhavas ambaŭ.
`ABI_VERSIO = 3`. La ŝlosilaj punktoj:

- la kvin novaj vokoj `21`–`25` (`SYS_KREI_KUNHAVAN`, `SYS_MAPI_KUNHAVAN`,
  `SYS_MALMAPI`, `SYS_FRAMBUF`, `SYS_RESURSOJ`) kaj la sola nova erar-kodo
  `NENIU_MEMORO = -12`; `-1`, `-3`, `-9`, `-13`, `-17` kaj `-28` restas kiel
  antaŭe kaj etendiĝas al la novaj objektoj;
- la kapablotabelo kreskas de 16 al 128 fendoj (`Tenilo::MAKSA_INDEKSO = 127`),
  kun la novaj permesbitoj `LEGA` (8) kaj `SKRIBA` (16), `KUNHAVAJ = 24`;
- novaj `#[repr(C)]`-strukturoj `KunhavaMapo` (16 B), `FrambufaInformo` (24 B)
  kaj `ResursaRekordo` (40 B), kun kompiltempaj grandasertoj;
- la frambufa tenilo `KOMENCA_FRAMBUFA_TENILO = 0x101` estas instalita nur en
  la starta ŝelo (procezo `1`), se la praŝarĝilo liveris frambufan fizikan
  informon; la startaj reĝimoj restas `2`–`7`, sen `REĜIMO_SESIO`, kaj
  `SYS_FRAMBUF_AGORDI` ne ekzistas.

**Akcepto (K1, K2, K3, K8).** La kriterioj de
[ABI-3-K1-K2.md](ABI-3-K1-K2.md) §7 kaj §9 estas kovritaj de la kerna kodo:
K3 baziĝas sur la ekzista Ring 3-escepta traktilo, kiu izolas la kvin esceptojn
`#PF`, `#GP`, `#DE`, `#OF` kaj `#UD` al la kulpa procezo, kaj K8 sur
`SYS_RESURSOJ` kun la 40-bajtaj `ResursaRekordo`-j.

**Pruvoj kaj limoj.**

- La pruvokatalogo en §3.1 enhavas 52 Kani-pruvojn; **`kunhava.rs` ne havas
  `#[kani::proof]`**, do la kunhava vivociklo, la frambufa mapado kaj la
  resursa kalkulo ne estas formale pruvitaj.
- Gastigantaj unu-testoj: `kernologiko::abi` pri `Tenilo` (4 B), `Mesago`
  (96 B), `ABI_VERSIO == 3` kaj la sinsekvaj unikaj numeroj `1`–`25`, plus la
  testo `virtualaj_fenestroj_ne_interkovras` en `kunhava.rs`; la novaj
  strukturoj grandasertas kompiltempe en `registro.rs` (16/24/40 B).
- QEMU: `horizonto` uzas ankoraŭ la ABI 2-scenarojn; ne ekzistas aparta
  ABI 3-QEMU-scenario, kaj el la kvin Ring 3-esceptoj nur `#PF` kaj `#UD`
  havas scenaron. Ne rajtas aserti, ke la ABI 3-vokoj estis pruvitaj en QEMU.
- La DI-rulo `335e754` (62 verdaj taskoj, vidu M20-B) kovras la tutan
  Kani-matricion; Kani kaj Miri ruliĝas nur en DI, ne loka.

**Resto.** Malfermitaj decidoj (Kani-pruvoj por K1/K2/K8, ABI 3-QEMU-scenario,
`SYS_FRAMBUF_AGORDI`, KASLR por la kunhava areo) listiĝas en
[ABI-3-K1-K2.md](ABI-3-K1-K2.md) §11; la SMP-rilato al M21 estas priskribita
supre.

---

## 6. Inĝenieraj decidoj

| Decido | Kialo | Kosto |
| --- | --- | --- |
| Neniu ekstera Rust-dependaĵo | Aŭdebleco, riparebleco, plena kontrolo | Pli da propra kodo |
| Du praŝarĝaj protokoloj | PVH por rapida `cargo run`; MB2 por reala ISO | Du analiziloj kaj du magioj |
| Esperanto en kodo kaj dokumentaro | Konsekvenco kaj distingiĝo | Malpli da kontribuantoj |
| Identeca mapo | Simpla praŝarĝo kaj aliro al MMIO | Ne plene izolita; W^X nur laŭ sekcioj |
| Statikaj kernaj strukturoj | Sen kerna kupo; antaŭvidebla memoro | Fiksaj limoj (8 fadenoj, ...) |
| Interromp-malŝaltaj kritikaj sekcioj | Unuprocesora; simpla kaj sendependa de ŝlosiloj | Ne skaliĝas al SMP |
| `EOI` antaŭ la traktilo | La traktilo rajtas ŝanĝi kuntekston; la sekva tiko devas alveni | Pli da nestitaj interrompoj |
| PIT-kalibrado de la APIC | Busfrekvenco ne estas arkitekture legebla | 50 ms da starta prokrasto |
| 4 GiB fizika limo | Bitara indekso kaj identeca mapo | Ne subtenas pli da ĉefmemoro |
| Kopiataj mesaĝoj | Sendanto povas tuj reuzi sian bufron | 64-bajta limo |
| Sama virtuala adreso por la sekreta paĝo | La pruvo montras fizikan izoladon, ne nur malsamajn adresojn | Nur unu paĝo por procezo; la dua paĝo restas viktima provo |
| Unu `planisto::lanĉi()` por ambaŭ procezoj | La du procezoj vere interplektiĝas; neniu dua starta vojo | La praŝarĝo devas decidi la tutan aron antaŭe |
| Kani-pruvoj sur malgranda bitaro | Traktebla stato-spaco | La pruvoj ne kovras la 1M-kadran instancon |

---

## 7. Teknika ŝuldo (prioritatigita)

| Prioritate | Ŝuldo | Efiko | Rimedo |
| --- | --- | --- | --- |
| Alta | Neniu `fork`; `SYS_LANĜI` kaj `SYS_EXEC` kovras la dinamikan lanĉon | Ne eblas kopii adresan spacon | Post 1.0 |
| Alta | Ring 3-esceptoj ekster `#PF`, `#GP`, `#DE`, `#OF` kaj `#UD` haltigas la sistemon | Ne rekaptebla eraro por la ceteraj vektoroj | Post 1.0 |
| Alta | `Kunhavigita<T>` kaj la kernaj tabeloj dependas de unuprocesora aliro; APIC/GIC, planisto kaj TLB ne havas SMP-kontrakton | Samtempaj CPU-oj povas korupti staton, duoble liberigi kadrojn aŭ uzi malnovajn mapojn | M21-A–E: po-CPU-stato, IRQ-sekuraj spinŝlosoj, IPI, fora TLB-konfirmo kaj QEMU-streĉprovoj sur ambaŭ arkoj |
| Malalta | Dokumentoj kaj `Cargo.toml` povas malkongrui | Konfuzaj eldonoj | `tools/versio.sh --kontroli` en `just kontroli` |
| Meza | Neniu ĝenerala `mmap`; la uzanta kupo nur pligrandiĝas per `SYS_BRK` | Neniu mapado de dosieroj aŭ malmapado | Post 1.0 |
| Meza | Neniu IOMMU | Aparata DMA ne estas izolita | M20 |
| Meza | Frambufo sen rulumo | Malbona uzsperto | M6-poste |
| Malalta | `Kunhavigita::akiri` liveras krudan montrilon el `&self` | La derivo de referenco devas esti eksplicita `unsafe` | reviziita (M17 F5); la disciplino restas dokumentita |

---

## 8. Difino de «1.0»

MiKerno atingos 1.0 kiam ĉiuj jenaj kriterioj estos plenigitaj. La revizio de
0.8.4 (M18 Fazo 5) konfirmas, ke ili ĉiuj estas plenigitaj; la eldono 1.0 mem
venos kun M19, kiu finigas la plenan pruvaron.

| # | Kriterio | Stato | Pruvo |
| --- | --- | --- | --- |
| 1 | `horizonto` (aŭ alia uzanta procezo) ruliĝas en Ring 3 kun propra adresa spaco, sen povoj legi la kernon aŭ alian procezon. | Plenumita | Privataj `PML4`/`PDPT`-oj por ĉiu procezo; la scenaro «viktimo kaj spiono» montras la saman sekretan virtualan adreson super malsamaj kadroj kaj `#PF` (`erarkodo=0x4`) por la spiono. La suma kontrolo `[memoro] izolado (bone)` komparas la liberajn kadrojn antaŭ/post la scenaro. |
| 2 | Sistemvokoj `SKRIBI`, `FINI`, `CEDI`, `SENDI` kaj `RICEVI` funkcias kaj estas dokumentitaj en `libmikerno`. | Plenumita | `libmikerno/src/syscall.rs` fiksas la numerojn `1`–`20`; `README.md` kaj `docs/VORTARO.md` priskribas ilin, kaj `tools/dokumentaro.sh --kontroli` certigas la kongruon. Ekde 0.9.1 la referenca tabelo de ABI 2 en README listigas ĉiujn dudek numerojn kun argumentoj, rezultoj kaj erar-kodoj. La Ring 3-scenaroj kaj `horizonto`/`saluto` uzas la vokojn. |
| 3 | IK havas apartajn finpunktajn objektojn, rajtojn kaj tempolimojn. | Plenumita | ABI 2: `FinaPunkto`, `Kapablo`, `Tenilo` kun du-nivela generacia kontrolo, `KREI_FINPUNKTON`/`DONI`/`REVOKI`/`FERMI`, revokaj vekoj (`-32`), sendblokado (`-11`), tro longa mesaĝo (`-90`), tempolimoj (`-110`, `SENFINA_TEMPOLIMO`), `IkStatistiko` kaj purigo ĉe proceza detruo. |
| 4 | Kadroj kaj paĝtabeloj estas liberigeblaj; longa testado ne elĉerpas memoron. | Plenumita | `detrui` liberigas la privatajn paĝtabelojn kaj la procezajn kadrojn (raporto `[procezo] N detruita: … kadroj liberigitaj`); la reuzoprovo kreas kaj detruas procezojn dekfoje kaj postulas saman nombron da liberaj kadroj antaŭ/post. La kvin QEMU-kombinaĵoj ripetas la kontrolon sen `MALBONE`. |
| 5 | La ISO estas konstruata de DI, kaj `fmt`, `clippy`, `konstruo`, `kani` kaj QEMU-smoka testo estas devigaj. | Plenumita | `.github/workflows/di.yml`: `kontroli-kaj-konstrui` rulas `just kontroli` kaj `just konstrui-arm`; `paki-iso` konstruas ambaŭ ISO-ojn; `miri-kontroli`, la 43-taskoj `kani-kontroli` kaj la kvin `qemu-kontroli` estas devigaj por verda pordego. La runo de 0.8.3 havis 53 verdajn taskojn. |
| 6 | La dokumentaro (README, ĉi tiu dokumento, sistemvoka referenco) estas kompleta kaj kongrua kun la kodo. | Plenumita | `tools/dokumentaro.sh --kontroli` komparas ĉiun `SYS_*`-numeron kun `README.md` kaj `docs/VORTARO.md`, inkluzive la referencan tabelon de ABI 2; `tools/versio.sh --kontroli` kovras README, ĉi tiun dokumenton, `AGENTS.md`, la retejon kaj la anoncon. La Ligo-komandoj kaj la startaj reĝimoj estas listigitaj en README, FLUOU §8 kaj la vortaro. |

---

## 9. Kvalita Konstitucio (neintertraktebla)

> **Valideco.** Ekde la 2026-11-15 ĉiu Fazo devas konformi al ĉi tiu
> konstitucio.
>
> **Ununura difino de «farita».** `just kontroli` (loke, sen Kani) **kaj** la
> DI-matrico `kani-kontroli` finiĝas sen eraro **kaj** la akcepto de la nuna
> Fazo montras la atenditajn liniojn (`arm64`: `just ruli-arm` kaj
> `just ruli-iso-arm`; `x86_64`: la PVH- kaj ISO-startoj). **Ĉiu ruĝa
> kontrolo signifas, ke la tasko ne estas farita**; oni ne rajtas diri, ke ĝi
> «jam efektiviĝis».

### 9.1. Tri neintertrakteblaj reguloj

1. **Malpermesite ŝanĝi la kontrolon por ke ĝi pasu.** Oni ne aldonu
   `#[allow(...)]`, ne malaltigu nivelojn de la statika analizo (`-D warnings` restas), ne
   forigu aŭ komentu malsukcesajn testojn aŭ pruvojn, kaj ne uzu
   `kani::assume` por mallarĝigi la enigan spacon kaj kaŝi kontraŭekzemplon.
2. **Se `#[allow]` estas vere necesa**, skribu la kialon kiel komenton en
   Esperanto kaj listigu ĝin aparte en la respondo, atendante la aprobon de la
   uzanto:
   ```rust
   // PERMESO-JUSTIFIKO: la eroj de la fw_cfg-dosierujo havas fiksan longon
   // de 64 bajtoj, do la indeksoj estas garantiitaj de la protokolo.
   #[allow(clippy::indexing_slicing)]
   ```
3. **Ĉiu liveraĵo inkluzivu veran komandan eligon** — la finan eligon de
   `just kontroli` kaj la konkludon de la DI-matrico `kani-kontroli` (kun la
   protokoloj de la malsukcesintaj pruvoj). Sen eligo = sen plenumo.

### 9.2. La pordego de MiKerno

La originala `just di` ne ekzistas en MiKerno; la ekvivalento estas
`just kontroli`, kiu vokas:

- `bash tools/versio.sh --kontroli`;
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --release -- -D warnings`;
- `cargo clippy -p mikerno --release --target aarch64-unknown-none -- -D warnings`;
- `cargo clippy -p horizonto -p saluto --release --target aarch64-unknown-none -- -D warnings`;
- `cargo build --workspace --release`.

Kani ne estas parto de `just kontroli`: ĝi ruliĝas nur en DI, po unu tasko por
ĉiu pruvo (§4.7–§4.8). Sammaniere Miri ne estas parto de `just kontroli`; la
tasko `miri-kontroli` en DI rulas `just miri` (nokta Rust + Miri) super la
unu-testoj de `kernologiko`.

Aldone, la liveraĵo de Fazo inkluzivu la akceptajn startojn difinitajn en
[ARM.md](ARM.md) §11 aŭ en la koncerna mejloŝtono: `just ruli-arm`,
`just ruli-iso-arm`, `tools/run-qemu.sh release` (PVH) kaj
`tools/run-qemu.sh iso`. Do anstataŭ unu `just di`, MiKerno havas la lokan
pordegon `just kontroli`, la DI-matricon `kani-kontroli` kaj la platformajn
akceptojn. Ekde 2026-11-16 `just kontroli` ne plu enhavas Kani-on; `cargo kani`
ruliĝas nur en GitHub Actions, po unu pruvo (§4.7–§4.8).

### 9.3. `#[allow]`-esceptoj

Ĉiuj antaŭkonstituciaj esceptoj estis forigitaj: la du
`cfg_attr(target_arch = "x86_64", allow(dead_code))` de `komuna.rs` kaj la
`allow(clippy::mut_from_ref)` de `Kunhavigita` foriĝis en M17 Fazo 5 (0.7.4),
kaj la `cfg_attr`-aj `allow(dead_code)`/`allow(unused_imports)` por `aarch64`
(M15) kaj la `allow(dead_code)` ĉe strukturaj bufroj en M18 Fazo 4 (0.8.3).
`grep -r '#\[allow'` tra la laborloko nun trovas nenion. Oni ne aldonu novajn sen
la aprobo de la uzanto laŭ §9.1; kiam Fazo tuŝas eventualan escepton, ĝi ricevu
`PERMESO-JUSTIFIKO`-komenton.

---

*Ĉi tiu dokumento estas vivanta; ĝisdatigu ĝin kune kun ĉiu mejloŝtono.*
