# Aparata izolado — minacmodelo kaj starta kontrakto (M20-A)

> Stato: 2026-12-01 · M20-A · versio 0.10.0 · ABI 2 · MIT
>
> Ĉi tiu dokumento estas la deviga kontrakto de M20 antaŭ la efektivigaj fazoj
> B–J. La plano de la mejloŝtono restas en
> [`MEJLOSTONOJ.md`](MEJLOSTONOJ.md) §M20; ĉi tie oni fiksas la minacmodelon,
> la komunan IOMMU-interfacon, la SBDF/domajnan posedmodelon kaj la
> *fail closed*-stato-maŝinon. La pura stato-maŝino loĝas en
> [`kernologiko/src/aparata_izolado.rs`](../kernologiko/src/aparata_izolado.rs).

---

## 1. Celo kaj limo

M20 malhelpas, ke PCI-aparato legu, skribu aŭ interrompu ekster eksplicite
rajtigita DMA-mapado. La nuna breĉo de M17 estas reala: la `virtio-blk`-vicoj
loĝas en kernaj kadroj kaj atingeblas per la identeca mapo. Post kiam la
aparato rajtas regi la buson, ĝi agas sendepende de la kerna programaro; la
IOMMU estas la sola limo, kiu tiam validas.

La limo de M20 estas la PCI-aparato kaj la transporto, kiun oni efektive
ligas al IOMMU:

- `x86_64`: Intel VT-d (`DMAR`) aŭ AMD-Vi (`IVRS`);
- `arm64`: SMMUv3 por PCIe;
- Arm VirtIO-MMIO restas eksplicite neizolita ĝis aparta SMMU-subteno por tiu
  transporto estos pruvita, aŭ ĝis ĝi estas malŝaltita en sekureca produktada
  agordo.

M20 ne rajtas esti priskribata kiel izolado de aparatoj, kiuj ne estas ligitaj
al la IOMMU.

## 2. Minacmodelo

### 2.1. Atakanto kaj kapabloj

La atakanto estas **malica aŭ fuŝa PCI-funkcio**, kiu jam rajtas regi la buson
(bus mastering) kaj sendi MSI-ojn. Post tiu momento ĝi ne plu obeas la
kernajn ŝoforprogramojn: ĝi povas fari arbitrajn DMA-petojn kaj arbitrajn
MSI-ojn, sendepende de tio, kion la kerno intencis.

| Kapablo de la atakanto | Sen IOMMU | Kun M20 |
| --- | --- | --- |
| Legi arbitran fizikan memoron per DMA | eblas | nur eksplicitaj IOVA-mapoj de la propra domajno |
| Skribi al arbitra fizika memoro | eblas | nur mapitaj paĝoj kun skriba permeso |
| Uzi antaŭan aŭ fremdan DMA-bufron | eblas | nevalida IOVA → IOMMU-foresto, neniu skribo |
| Sendi MSI al arbitra vektoro | eblas | nur readresitaj permesitaj fontoj |
| Kaŝi sin per `passthrough` aŭ identa mapo | eblas | malpermesite; *fail closed* |
| Venki la izoladon per falsa firmware-tabelo | eblas | tabeloj estas nefidataj kaj validigataj |

La atakanto povas ankaŭ:

- ignori la ordon de la ŝoforo (skribi antaŭ ol ĝi ricevas la bufon);
- ripeti aŭ transdoni priskribilojn;
- prezenti sin kiel alia funkcio de la sama aparato;
- generi misfunkciojn por kaŝi alian efikon.

### 2.2. Garantioj de M20

1. Ĉiu DMA-peto estas tradukata per la domajno de la koncerna SBDF; la
   rezulto estas fizika adreso aŭ IOMMU-foresto.
2. Ĉiu aparato ricevas propran domajnon. Nur eksplicite dividita memoro
   rajtas esti mapita en pli ol unu domajnon.
3. Neniu nerekta identa mapo, `passthrough`-domajno aŭ silenta IOMMU-bypass
   estas permesata.
4. IOMMU-foresto estas registrata kun la unuo, SBDF, IOVA, direkto kaj
   domajno, kaj malŝaltas aŭ izolas nur la kulpan aparaton.
5. Bus Mastering estas malŝaltita ĝis la aparato estas identigita, ligita al
   izolita domajno kaj ĉiuj necesaj mapoj estas instalitaj kaj malvalidigitaj.
6. Mankanta, nekonata aŭ misa IOMMU-tabelo, nekompleta kovro aŭ malsukcesa
   mapado signifas *fail closed*: la aparato ne startas.

### 2.3. Ekster la minacmodelo

- Kompromitita IOMMU-firmvaro aŭ IOMMU-aparataro, kiu ne plenumas sian
  kontrakton.
- Atakoj el la procesoro (Ring 0, ceteraj domajnoj, spektraj kanaloj).
- Fizika aliro al la maŝino aŭ anstataŭigo de aparatoj.
- Aparatoj kaj transportoj ne ligitaj al IOMMU (la nuna Arm VirtIO-MMIO).
- Malrifuzado: la atakanto povas daŭre misfunkcii ene de sia propra domajno.
- MSI-readresado sur `arm64` apartenas al GIC ITS, ne al SMMUv3; M20 traktas
  ĝin en aparta fazo (M20-I).

## 3. Komuna IOMMU-interfaco

Ĉiuj malantaŭoj (VT-d, AMD-Vi, SMMUv3) plenumas la saman interfacon
`kernologiko::aparata_izolado::Iommu`:

| Operacio | Signifo |
| --- | --- |
| `unuoj()` | la malkovritaj kaj validigitaj IOMMU-unuoj |
| `ligi(sbdf, domajno)` | ligas la funkcian identecon al *deny all*-domajno |
| `mapigi(domajno, iova, kadroj, permesoj)` | instalas tradukon por IOVA-intervalo |
| `malmapigi(domajno, iova, longo)` | forigas tradukon post fino de DMA |
| `malvalidigi(domajno, iova, longo)` | malvalidigas kaŝmemorigitajn tradukojn |
| `misfunkcio()` | legas la sekvan atendan IOMMU-misfunkcion |
| `malŝalti(sbdf)` | malŝaltas la aparaton; busa regado restas malŝaltita |

La interfaco ne ricevas krudajn fizikajn adresojn el uzantlando. `mapigi`
akceptas nur IOVA-ojn, kiujn la kerno elektis, kaj la *kernajn* kadrojn, kiujn
la DMA-mapilo jam alokis kaj posedas. Ring 3 vidas nur virtualajn adresojn;
ĝi neniam provizas fizikan adreson nek elektas IOVA-on.

Pliaj reguloj:

- Ĉiu domajno komenciĝas kiel *deny all*; mapo aldonas nur la eksplicitajn
  legajn aŭ skribajn rajtojn.
- IOVA estas paĝ-aliniiĝinta, kaj la mapada longo estas oblo de la paĝgrando.
- Firmware-datumoj (ACPI, FDT, tabelkapoj, registrokapabloj) estas
  nefidataj; la analizilo validigas longon, alineigon, checksum-on kaj
  aparatan skuopon antaŭ ol uzi ilin.
- La mapado kaj malmapado estas eksplicitaj; neniu silenta rezerva vojo aŭ
  sinkrona kontrolbuklo rajtas kaŝi IOMMU-foreston.

## 4. SBDF kaj domajna posedmodelo

1. Ĉiu PCI-funkcio estas identigata per segmento, buso, aparato kaj funkcio
   (SBDF); la identeco konserviĝas por la tuta vivociklo.
2. Aparatoj ne estas kunfandataj laŭ vendor/device ID. La origina
   firmware-skuopo konserviĝas.
3. Ĉiu funkcio ricevas propran domajnon. Aparta funkcio de plurfuncia aparato
   estas aparta izola unuo.
4. Nur eksplicite dividita memoro rajtas esti mapita en pli ol unu domajnon;
   la mapo estas registrita en ĉiu koncerna domajno.
5. Ligita domajno restas *deny all* ĝis la DMA-mapilo instalas la postulatajn
   tradukojn.

## 5. Aparata stato kaj transiroj

Ĉiu aparato havas unu el kvar statoj:

| Stato | Signifo | Busa regado |
| --- | --- | --- |
| `nefidata` | nekonata aŭ neidentigita | malŝaltita |
| `izolita` | ligita al propra domajno, mapita kaj malvalidigita | rajtigita |
| `aktiva` | la ŝoforo funkciigas la aparaton | rajtigita |
| `malŝaltita` | eraro, retiriĝo aŭ IOMMU-misfunkcio | malŝaltita |

```text
                  izoli(domajno)                 starti()
  nefidata ─────────────────────────▶ izolita ─────────────▶ aktiva
     │                                   │                     │
     │ malsukcesa detekto,               │ malŝalto, retiriĝo  │ malŝalto,
     │ ligo aŭ mapado                    │ aŭ misfunkcio       │ retiriĝo aŭ
     ▼                                   ▼                     │ misfunkcio
  malŝaltita ◀──────────────────────────┴─────────────────────┘
```

La transiroj estas la sekvaj:

| El | Evento | Al | Postulo |
| --- | --- | --- | --- |
| `nefidata` | `izoli(domajno)` | `izolita` | sukcesa detekto, ligo, ĉiuj mapoj kaj malvalidigo |
| `nefidata` | eraro aŭ retiriĝo | `malŝaltita` | *fail closed* |
| `nefidata` | nenia agado | `nefidata` | nekonata aparato restas nekontaktita |
| `izolita` | `starti()` | `aktiva` | la ŝoforo ekfunkciigas la aparaton |
| `izolita`, `aktiva` | `malŝalti()` | `malŝaltita` | eraro, retiriĝo aŭ administra decido |
| `izolita`, `aktiva` | `misfunkcio(kulpo)` | `malŝaltita` | nur la kulpa SBDF |
| `malŝaltita` | `izoli(domajno)` | rifuzita | restas `malŝaltita` |

Nekonata aparato restas `nefidata`. Neniu vojo rajtas ŝalti busan regadon
antaŭ la transiro al `izolita`. La stato estas la sola fonto de tiu permeso:
`Aparato::busa_regado()` derivas ĝin el la stato, do aparta flago ne povas
ŝalti ĝin.

## 6. Fail-closed-regulo

La jenaj reguloj estas devigaj por ĉiu efektiviga fazo de M20:

1. **Neniu busa regado antaŭ izolo.** La PCI Command Register restas sen Bus
   Mastering ĝis la domajno, la mapoj kaj la malvalidigo estas kompletaj.
2. **Neniu pastra defaŭlto.** `passthrough`, identa mapo kaj silenta bypass
   estas malpermesitaj, ankaŭ kiel provizora starta agordo.
3. **Ĉiu aparato havas sian domajnon.** Kunfandi aparatojn aŭ cedi al ili
   pli vastan domajnon malakceptas la Fazon.
4. **Firmware estas nefidata.** Tabelkapoj, longoj, SBDF-skuopoj kaj
   registrokapabloj validiĝas antaŭ la unua MMIO-skribo.
5. **Neniu liberigo dum DMA.** Oni unue ĉesigas aŭ elĉerpas la aparaton,
   atendas la kompletigon, malmapas, malvalidigas la IOTLB-on, kaj nur poste
   liberigas la kadrojn.
6. **Misfunkcio estas limigita.** La fault-pado ne dereferencas la nevalidan
   IOVA-on; ĝi registras la okazon kaj malŝaltas nur la kulpan aparaton.
7. **Neniu kaŝita arm64-aserto.** VirtIO-MMIO sur `arm64` daŭre atingas
   memoron sen SMMUv3; la lanĉa mesaĝo kaj la dokumentaro diru tion.
8. **Neniu parser-testo estas aparata pruvo.** Gastigaj unuotestoj pruvas
   analizadon kaj la staton; ili ne pruvas paĝtabelojn, IOTLB-invalidigon,
   busan regadon aŭ realan IOMMU-foreston.

## 7. Arkitektura limo

| Platformo | Transporto | IOMMU | Stato en M20 |
| --- | --- | --- | --- |
| `x86_64` | PCI (ECAM aŭ `0xCF8/0xCFC`) | Intel VT-d aŭ AMD-Vi | izolita vojo |
| `arm64` | PCIe ECAM | Arm SMMUv3 | izolita vojo |
| `arm64` | VirtIO-MMIO | neniom | eksplicite neizolita |
| ambaŭ | MSI/MSI-X | VT-d/AMD-Vi intremap aŭ GIC ITS | aparta fazo (M20-F, M20-I) |

La sekureca agordo de M20 aŭ malŝaltas VirtIO-MMIO, aŭ klare markas ĝin
neizolita. IOMMU izolado ne estas asertata por aparato, kiun la firmware ne
ligas al la IOMMU.

## 8. Akcepto de M20-A

La stato-maŝino kaj la identecaj tipoj efektiviĝis en
`kernologiko::aparata_izolado` kun gastigaj unuotestoj:

| Testo | Kion ĝi pruvas |
| --- | --- |
| `nova_aparato_estas_nefidata_kaj_sen_busa_regado` | nekonata aparato ne rajtas busan regadon |
| `izolita_kaj_aktiva_rajtas_busan_regadon` | nur la du rajtigitaj statoj ŝaltas ĝin |
| `ĉiu_erara_aŭ_nekonata_stato_lasas_busan_regadon_malŝaltita` | nur `izolita`/`aktiva` permesas ĝin |
| `ŝoforo_ne_startas_antaŭ_izolo` | `starti` antaŭ `izoli` eraras kaj lasas la staton |
| `duobla_izolo_estas_rifuzata` | domajno ne ŝanĝiĝas silente |
| `malfunkcio_malŝaltas_nur_la_kulpan_aparaton` | fremda misfunkcio ne malŝaltas la aparaton |
| `malŝaltita_aparato_ne_reizoliĝas` | *fail closed* sen revivigo |
| `sbdf_rifuzas_valorojn_ekster_la_kampoj` | nevalidaj aparata/funkcia numeroj |
| `sbdf_valoro_pakas_la_kvar_kampojn` | stabila requester ID |
| `iova_postulas_paĝan_aliniiĝon` | nealiniiĝinta IOVA rifuziĝas |

Ĉi tiu akcepto ne pruvas aparatan konduton. La realajn IOMMU-programadon,
fault-padon kaj Bus Mastering malŝalton pruvas la fazoj M20-B ĝis M20-J per
la QEMU-profiltestoj kaj la negativaj DMA-provoj.

La sekvaj fazoj ne komenciĝas antaŭ ol ĉi tiu SBDF/domajna posedmodelo kaj la
fail-closed-regulo estas reviziitaj.
