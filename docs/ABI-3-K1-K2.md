# ABI 3 — efektivigita kontrakto por K1, K2, K3 kaj K8

> **Stato:** efektivigita en 0.10.1 (2026-12-20). `ABI_VERSIO = 3`.
> La ĉefaj efektivigaj ŝanĝoj estas en `66d4e32`; `b910826` riparis DI-fiaskojn.
>
> `ABI 2` (vokoj `1`–`20`) restas la antaŭa frostigita kontrakto. Ĉi tiu
> dokumento fiksas la aldonan formon de `ABI 3`: la vokoj `21`–`25` por
> K1 (kunhava memoro), K2 (frambufa kapablo), K3 (Ring 3-paneo) kaj
> K8 (resursoj). La efektivigo estas en la kerno kaj `libmikerno`; ĝi ne
> inkluzivas la ankoraŭ ne ekzistantajn H2-sesiajn aŭ SMP-partojn.

Normaj fontoj: [`README.md`](../README.md) §«Referenca tabelo de ABI 2 kaj ABI 3»,
[`MEJLOSTONOJ.md`](MEJLOSTONOJ.md), Horizonto
[`HORIZONTO.md`](../../horizonto/docs/HORIZONTO.md) §7 kaj
[`KONTRAKTOJ.md`](../../horizonto/docs/KONTRAKTOJ.md) §6.

---

## 1. Celo kaj limo

`ABI 3` estas **aldona** por la dudek ekzistantaj vokoj: la numeroj `1`–`20`,
iliaj argumentoj, rezultoj kaj erar-kodoj restas senŝanĝaj. La novaj vokoj
estas `21`–`25`. La sola aldonita erar-kodo-konstanto estas `-12`
(`NENIU_MEMORO`); `-1`, `-3`, `-9`, `-13`, `-17` kaj `-28` jam ekzistis antaŭ
ABI 3 kaj nun ankaŭ estas uzataj de la novaj vokoj.

La kontrakto priskribas nur tion, kion la efektivigita ABI 3 liveras:

- krei, mapi, malmapi, fermi kaj revoki kunhavan memorobjekton (K1);
- ricevi kaj mapi la frambufan objektkapablon kaj legi ĝian geometrion (K2);
- legi procezajn kaj resursajn nombrojn por D09/D10 (K8);
- la ringan isoladon de la kvin Ring 3-esceptoj (`#PF`, `#GP`, `#DE`, `#OF`,
  `#UD`) (K3).

Ne en la kontrakto: reĝima agordo de la frambufo (`SYS_FRAMBUF_AGORDI` ne
ekzistas), `virtio-gpu`, dinamika ligilo, `fork`/COW, enigaj eventoj,
dosierujaj kapabloj kaj aparta sesia reĝimo (`REĜIMO_SESIO` ne ekzistas).

## 2. Versia strategio

1. `ABI_VERSIO` estas `3` en `libmikerno`. La biblioteko kaj la kerno estas
   publikigataj kune; ne ekzistas miksita ABI-garantio.
2. La vokoj `1`–`20` konservas siajn numerojn, argumentojn, rezultojn kaj
   erar-kodojn. Ili estas rekompilataj kontraŭ la nova `libmikerno`, ĉar la
   kapabla tabelo pligrandiĝis.
3. `Tenilo` restas 32-bita (8 bitoj da indekso, 24 bitoj da generacio).
   `Permesoj` restas 8-bita. La kapabla tabelo estas `[[KapabloEniro; 128]; 8]`;
   `Tenilo::MAKSA_INDEKSO` estas `127`. La komenca tenilo restas `0x100`
   (indekso `0`, generacio `1`).
4. La frambufa tenilo de la starta ŝelo estas fendo `1`:
   `KOMENCA_FRAMBUFA_TENILO = 0x101` (indekso `1`, generacio `1`). La kerno
   instalas la frambufan objektkapablon `TIPO_FRAMBUFO` en fendon `1` de
   procezo `1` (`ŝelo`, `REĜIMO_ŜELO`) nur se `frambufa_fizika_informo()`
   ekzistas; procezo `2` estas `fono` (`REĜIMO_FONO`). La startaj reĝimoj
   restas `2`–`7` (`REĜIMO_SEKRETO = 2`, `REĜIMO_SPIONO = 3`,
   `REĜIMO_EXEC = 4`, `REĜIMO_FONO = 5`, `REĜIMO_ŜELO = 6`,
   `REĜIMO_NEVALIDA = 7`).
5. Horizonto ankoraŭ uzas la ekzistantajn ABI 2-testscenarojn; la ABI 3-vokoj
   estas dokumentitaj kaj haveblaj, sed `horizonto` ne havas apartan ABI 3
   QEMU-scenaron en ĉi tiu versio.
6. La kapabloj estas startigitaj per la ekzistanta `SYS_DONI` kaj IPC; ABI 3
   ne aldonas specialan procezlanĉan vokon.

## 3. Novaj vokoj

| Nr | Nomo | Argumentoj | Rezulto |
| --- | --- | --- | --- |
| 21 | `SYS_KREI_KUNHAVAN` | `grando`, `permesoj`, `0`, `0` | `Tenilo` aŭ negativa eraro |
| 22 | `SYS_MAPI_KUNHAVAN` | `tenilo`, `permesoj`, `eligo`, `0` | `0` aŭ negativa eraro |
| 23 | `SYS_MALMAPI` | `tenilo`, `0`, `0`, `0` | `0` aŭ negativa eraro |
| 24 | `SYS_FRAMBUF` | `tenilo`, `eligo`, `permesoj`, `0` | `0` aŭ negativa eraro |
| 25 | `SYS_RESURSOJ` | `celo`, `grando`, `0`, `0` | nombro da rekordoj aŭ negativa eraro |

La argumenta ordo sekvas la ekzistantan ABI: `rdi`/`rsi`/`rdx`/`r10` sur
`x86_64`, `x0`–`x3` sur `arm64`.

### 3.1 `SYS_KREI_KUNHAVAN` (21)

`grando` estas la logika grandeco en bajtoj. La objekto estas **nuligita** kaj
fizike kontinua; `logika_grando` konservas la originalan peton, dum la fizikaj
paĝoj kaj `KunhavaMapo.grando` rondigitas supren al `KADRA_GRANDO` (4 KiB).

- Nur Ring 3; `permesoj` devas esti ekzakte `LEGA` (`8`) aŭ `KUNHAVAJ` (`24`).
  Ĉiu alia valoro (inkluzive `0`, nur `SKRIBA` aŭ nekonata bito) → `-1`.
- `grando == 0`, `grando > MAKSA_KUNHAVA_GRANDO` aŭ `posedanto == 0` → `-1`.
- `MAKSA_KUNHAVA_GRANDO = 64 MiB`; maksimume `MAKSAJ_KUNHAVAJ = 64` objektoj.
  La objekta tabelo estas kontrolata antaŭ la kadro-alokado; elĉerpiĝo → `-28`.
- Neniu kontigua intervalo da fizikaj kadroj → `-12`.
- La kreinto ricevas la petitan permesaron en kapabla fendo; `REVOKI` **ne**
  estas aldonata nek donata al la posedanto. Se la kapabla tabelo plenas, la
  objekto estas liberigita kaj la voko redonas `-28`.
- La referenckalkulo de la objekto komenciĝas je `1`.
- Sukceso redonas `Tenilo`; ĝi estas la sola eligo. La longon de la efektiva
  mapado raportas `SYS_MAPI_KUNHAVAN` per `KunhavaMapo`.

La posedanto regas la vivon de la objekto: ĝia morto (aŭ la fermo de ĝia lasta
posedanta tenilo) revokas la objekton eĉ se aliaj procezoj ankoraŭ havas
tenilojn. `SYS_REVOKI` ne estas uzebla por kunhava aŭ frambufa objektkapablo,
ĉar tiuj kapabloj neniam portas `REVOKI`; voko `SYS_REVOKI` kun ili redonas
`-1` (ankaŭ por la posedanto). Finpunktoj ankoraŭ uzas la revoktan vojon per
`REVOKI`.

### 3.2 `SYS_MAPI_KUNHAVAN` (22)

Mapas la objekton en la nunan procezon; la vokanto **ne** fiksas adreson.

- Nur Ring 3 kaj `eligo != 0`; alie `-1`.
- `el_permesoj` kun alta bito, nekonata bito aŭ nulo → `-1`.
- Nevalida tenilo aŭ kapablo ne de tipo `TIPO_KUNHAVA` → `-9`.
- `permesoj` devas esti ne-malplena subaro de la fontaj permesoj de la tenilo;
  `SKRIBA` postulas `LEGA` (do `SKRIBA` sola → `-13`). Malplena aro, ne-subaro
  aŭ nur `SKRIBA` → `-13` (`NEPERMITITA`).
- `eligo` devas esti skribebla uzanta regiono por 16-bajta `KunhavaMapo`; alie
  `-1`.
- Dua mapo de la sama tenilo en la sama procezo → `-17` (`NE_TROVITA`).
- La mapada tabelo estas plena (po procezo `MAKSAJ_MAPOJ_PO_PROCEZO = 80`,
  aŭ tutmonde `MAKSAJ_MAPOJ = 640`) → `-28`; same se la objekta mapada fenestro
  estus ekster la areo.
- Mankanta objekto → `-9`; mankanta fizika bazo de la objekto → `-12`;
  mankanta proceza registro post la rezervo → `-1`.
- Malsukceso de paĝmapado liberigas la jam mapitajn paĝojn kaj la mapadan
  rezervon, kaj redonas `-17` (ne `-12`).
- La virtuala bazo estas kalkulita de la kerno kiel
  `KUNHAVA_BAZO + fendo * MAKSA_KUNHAVA_GRANDO`, kie `fendo` estas la tutmonda
  indekso de la mapada tabelo `0..MAKSAJ_MAPOJ`; la mapada longo estas la
  rondigita `logika_grando`.
- La mapado estas uzanta kaj neplenumebla (`NX`). Kun `SKRIBA` ĝi ricevas
  `PaĝaPermesoj::UZANTA_DATUMOJ`, alie `PaĝaPermesoj::UZANTA_LEGA`.
- Sukceso skribas 16-bajtan `KunhavaMapo` al `eligo` kaj redonas `0`:

```rust
#[repr(C)]
pub struct KunhavaMapo {
    pub bazo: u64,   // virtuala, paĝ-aliniiĝinta
    pub grando: u64, // mapada longo, oblo de 4 KiB
}
```

La mapado ne posedas la fizikajn kadrojn. La objekto restas viva ĝis la
posedanto revokas ĝin aŭ fermas sian lastan tenilon; fermo de lasta fremda
tenilo simple forigas tiun referencon.

### 3.3 `SYS_MALMAPI` (23)

Malmapas la mapadon de `tenilo` en la nuna procezo. La tenilo restas valida.

- Nur Ring 3; ne-nulaj `rsi`, `rdx` aŭ `r10` → `-1`.
- Tenilo nevalida aŭ ne de tipo `TIPO_KUNHAVA` → `-9`.
- La tenilo ne havas mapadon en ĉi tiu procezo → `-17`.
- Sukceso malmapas la intervalon kaj redonas `0`.

`SYS_MALMAPI` ne liberigas la objekton, ne ŝanĝas ĝian referenckalkulon kaj ne
liberigas `mapanto`-fiksadon de frambufo.

### 3.4 `SYS_FRAMBUF` (24)

Mapas la frambufon en la nunan procezon kaj plenigas la geometrion.

- Nur Ring 3, `r10 == 0` kaj `eligo != 0`; alie `-1`.
- Nevalida tenilo → `-9` (antaŭ `el_permesoj`).
- `el_permesoj` kun alta bito aŭ nulo → `-1`.
- `permesoj` devas esti ekzakte `KUNHAVAJ` (`24`). Alia valoro: `0` aŭ
  nekonata bito jam falas en `el_permesoj` → `-1`; ne-nula konata alia aro
  (ekz. nur `LEGA`, nur `SKRIBA` aŭ `LEGA | SENDI`) → `-13`.
- `eligo` devas esti skribebla uzanta regiono por 24-bajta `FrambufaInformo`;
  alie `-1`.
- Nevalida tenilo aŭ kapablo ne de tipo `TIPO_FRAMBUFO` → `-9`.
- La fontaj permesoj de la tenilo devas inkluzivi ĉiujn petitajn permesojn;
  alie `-13`.
- `FrambufaInformo` (24 bajtoj) havas virtualan `bazo`-on; fizika frambufa
  adreso neniam transdonatas al Ring 3:

```rust
#[repr(C)]
pub struct FrambufaInformo {
    pub bazo: u64,              // virtuala mapada adreso (FRAMBUFA_BAZO)
    pub larĝo: u32,
    pub alto: u32,
    pub paŝo: u32,              // bajtoj po vico
    pub bitoj_po_pikselo: u8,   // 32
    pub ruĝa: u8,               // deŝovo de la ruĝa kanalo
    pub verda: u8,
    pub blua: u8,
}
```

- La mapada longo estas `paŝo × alto`, rondigita supren al 4 KiB; la virtuala
  bazo estas `FRAMBUFA_BAZO = KUNHAVA_FINO = 128 GiB`.
- La mapado estas `NX` kaj uzanta: sur `x86_64` `SKRIBA_SENKAŜE` (PCD), sur
  `arm64` normala uzanta RAM-mapado (`UZANTA_DATUMOJ`).
- Unu mapanto samtempe. La unua sukcesa `SYS_FRAMBUF` fiksas `mapanto` kaj
  `mapita` nur post kiam la mapado sukcesis. Dua mapo de la sama procezo → `-17`;
  alia procezo ol `mapanto` → `-13`; mankanta frambufa agordo → `-13`;
  mankanta proceza registro → `-17`; malsukceso de paĝmapado liberigas la jam
  mapitajn paĝojn kaj redonas `-12`.
- `mapanto`/`mapita` liberiĝas kiam la procezo mortas aŭ kiam `SYS_FERMI`
  forigas la lastan `TIPO_FRAMBUFO`-kapablon de la procezo (§4.3).
  `SYS_MALMAPI` ne validas por frambufa tenilo: ĝi postulas `TIPO_KUNHAVA` kaj
  redonas `-9`, kaj ĝi neniam tuŝas `mapanto`/`mapita`.

La frambufa konfigurado (`agordi_frambufon`) akceptas nur: `bazo != 0`,
paĝ-aliniiĝinta `bazo`, `bitoj_po_pikselo == 32`, `paŝo >= larĝo * 4`, kaj
`paŝo * alto != 0` kaj `<= FRAMBUFA_LIMGRANDO` (64 MiB). La frambufo devas havi
paĝ-aliniiĝintan fizikan bazon; alie la kerno ne instalas la frambufan
kapablon. `SYS_FRAMBUF` **ne** ŝanĝas la reĝimon, kaj `SYS_FRAMBUF_AGORDI` ne
ekzistas en ABI 3.

### 3.5 `SYS_RESURSOJ` (25)

Kopias `ResursaRekordo`-n por ĉiu viva procezo, same kiel `SYS_PROCEZOJ` kopias
`ProcezoRekordo`-n.

```rust
#[repr(C)]
pub struct ResursaRekordo {
    pub pid: u64,
    pub stato: u8,          // STATO_PRETA=1, STATO_KURANTA=2, STATO_MORTINTA=3
    pub rezervita0: [u8; 7],
    pub privata_bajtoj: u64, // bildo + stako + kupo (sen paĝtabeloj aŭ privataj mapoj)
    pub kunhavaj_bajtoj: u64, // unikaj kunhavaj objektoj mapitaj de la procezo
    pub kapabloj: u32,       // uzataj kapablofendoj
    pub finpunktoj: u32,     // aktivaj finpunktoj posedataj de la procezo
}
```

- Nur Ring 3, `celo != 0`, `grando >= 40` (grandeco de `ResursaRekordo`) kaj
  skribebla uzanta regiono; alie `-1`.
- La voko iteracias la identigilojn `1..MAKSAJ_PROCEZOJ` (do `1`–`7`, maksimume
  sep procezoj) kaj skribas maksimume `min(grando / 40, MAKSAJ_PROCEZOJ)`
  rekordojn por tiuj, kiuj ankoraŭ ekzistas; la rezulto estas la nombro da
  kopiitaj rekordoj.
- `privata_bajtoj` = `bildaj_limoj`-diferenco + `UZANTA_STAKO_GRANDE` (64 KiB)
  + `kupaj_limoj`-diferenco, kun saturigaj operacioj; ĝi ne kalkulas paĝtabelojn,
  privatajn mapojn aŭ aliajn kadrojn.
- `kunhavaj_bajtoj` = `kunhava::sumo_mapitaj_bajtoj(id)`: sumo de
  `logika_grando` de ĉiu objekto mapita de la procezo, nombrata unufoje por
  procezo (laŭ objekta ID), kun saturigaj adicioj.
- `kapabloj` = `ik::nombri_kapablojn(id)`: ĉiuj uzataj kapablotabelaj eroj,
  inkluzive de la defaŭlta finpunkta kapablo kaj objektkapabloj.
- `finpunktoj` = `ik::nombri_finpunktojn(id)`: aktivaj finpunktaj objektoj, kiujn
  posedas la procezo.
- `stato` estas rekte mapita el la proceza stato:
  `Preta → 1`, `Kuranta → 2`, `Mortinta → 3`.
- Proceza detruo/morto: `ik::purigi_procezon` unue vokas
  `kunhava::purigi_procezon`, poste malplenigas la kapablojn, malpliigas
  referencojn, revokas posedatajn objektojn al `procezo` kaj forigas posedatajn
  finpunktojn; poste `detrui_uzantan`/`planisto::morti` vokas
  `procezo::detrui`, kiu forprenas la procezan eron el la tabelo. Tial detruita
  procezo **ne plu aperas** en `SYS_PROCEZOJ` aŭ `SYS_RESURSOJ`; la stato
  `STATO_MORTINTA` estas difinita en la ABI, sed la nuna normala mortvojo tuj
  forigas la rekordon anstataŭ konservi ĝin ĝis sekva planista ciklo.

## 4. Ŝanĝoj al la ekzistantaj vokoj

### 4.1 `Permesoj`

`Permesoj` ricevas du novajn bitojn:

```rust
pub const LEGA: Self = Self(8);
pub const SKRIBA: Self = Self(16);
pub const KUNHAVAJ: Self = Self(8 | 16);
```

`PLENAJ` restas `SENDI | RICEVI | REVOKI` (`7`). `ĈIUJ` restas
`SENDI | RICEVI` (`3`). `el_bitoj` akceptas la konatajn bitojn `1`, `2`, `4`,
`8` kaj `16`; ĉiu alia bito estas `None`. `SYS_KREI_FINPUNKTON` akceptas nur la
finpunktajn bitojn (`1`, `2`, `4`); `LEGA` aŭ `SKRIBA` tie estas rifuzataj
per `-1`.

### 4.2 `SYS_DONI`

`SYS_DONI` transdonas kapablon de iu ajn speco. La petitaj permesoj devas esti
ne-malplena subaro de la fontaj; la fonta tenilo restas valida. Sukceso redonas
la novan `Tenilo`-n en la celo.

- La unua nivelo de eraroj: `el_permesoj` (alta bito aŭ nulo) → `-1`; nevalida
  fonta tenilo → `-9`; nevalida celo (`0` aŭ `>= MAKSAJ_PROCEZOJ` = `8`) → `-3`
  (en `ik::doni` same, kiam la kapablotabelo de la celo mankas por tiu
  identigilo); plena celo-tabelo → `-28`.
- Por **kunhava memoro** oni povas transdoni nur `LEGA` kaj `SKRIBA` kun
  `SKRIBA` postulanta `LEGA`; `REVOKI` aŭ alia bito → `-1` (per
  `IkEraro::NesufiĉajPermesoj`). La revoka rajto restas ĉe la posedanto.
- Por **frambufo** oni povas transdoni nur ekzakte `LEGA`, `SKRIBA` aŭ
  `KUNHAVAJ`; `REVOKI` aŭ alia aro → `-1`.
- Por **finpunkto** la petitaj bitoj restas `SENDI`, `RICEVI` kaj `REVOKI`;
  peto de `LEGA` aŭ `SKRIBA` ne estas subaro de la fontaj permesoj → `-1`
  (ne `-13`).
- La ĝenerala subaro-kontrolo `dono_permesita` malsukcesinta → `-1`; nekonata
  objektotipo → `-9`.
- Transdono de kunhava objekto pliigas la referenckalkulon; se ĝi saturiĝis,
  la fendo estas liberigita kaj la voko redonas `-9`. Transdono de frambufo ne
  ŝanĝas referenckalkulon. Finpunkta transdono pliigas la finpunktan
  referenckalkulon.
- La sendinto devas sendi la redonitan numeron al la celo per mesaĝo; la kerno
  ne faras tion aŭtomate.

### 4.3 `SYS_FERMI`

`SYS_FERMI` fermas unu lokan fendon.

- **Kunhava memoro**: unue forigas la mapadon de la nuna procezo, se ĝi
  ekzistas; poste malpliigas la objekto-referencon. Se la nuna procezo estas
  la posedanto kaj post la forigo ne restas `TIPO_KUNHAVA`-kapablo por la
  objekto en ĝia tabelo, la objekto revokiĝas (ĉiuj mapadoj kaj teniloj
  malaperas, la fizikaj kadroj liberiĝas). Alie la objekto restas viva.
- **Frambufo**: se post forigo de la frambufa kapablo ne restas `TIPO_FRAMBUFO`-
  kapablo por la objekto en la proceza tabelo, la kerno vokas
  `liberigi_frambufan_mapadon(procezo)`. Tio liberigas `mapanto`/`mapita` nur
  se `mapanto == Some(procezo)` kaj `mapita == true`. La frambufa objekto
  restas kerna posedaĵo.
- **Finpunkto**: senŝanĝa (C14); la referenco malaltiĝas kaj la finpunkto
  malaperas nur ĉe nulo.

### 4.4 `SYS_REVOKI`

- **Kunhava memoro kaj frambufo**: ĉar objektkapabloj neniam portas `REVOKI`,
  `SYS_REVOKI` redonas `-1` (`NesufiĉajPermesoj`) ankaŭ por la posedanto.
  Objektaj revokoj okazas per posedanta morto aŭ per la fina posedanta
  `SYS_FERMI`.
- **Finpunkto**: senŝanĝa (C14); postulas `REVOKI` kaj revokas la finpunkton
  tute.

### 4.5 `SYS_EXEC`, `SYS_LANĜI`, `SYS_MORTIGI`

- `SYS_EXEC` detruas la malnovan adrespacon: ĉiuj uzantaj mapadoj — ankaŭ la
  virtualaj fenestroj de kunhavaj objektoj kaj de la frambufo — malaperas el la
  aparata traduko, do malnovaj adresoj kaŭzas `#PF`. La kerna konsisto tamen
  **restas**: `kunhava::MAPADOJ` ne malplenigas, `mapanto`/`mapita` de la
  frambufo ne restarigas kaj la kapablotabelo ne foriĝas (la dokumentado de
  `anstataŭigi_spacon` diras: identigilo, kerna stako kaj kapabloj restas).
  Tial post `SYS_EXEC` la procezo tenas siajn tenilojn, kaj remapado de la sama
  tenilo redonas `-17` ĝis `SYS_FERMI`; la posedanto de kunhava objekto devas
  revoki aŭ fermi ĝin antaŭe, alie la objekto restas viva sen mapado.
- `SYS_LANĜI` ne heredigas kunhavajn aŭ frambufajn kapablojn; la nova procezo
  ricevas nur la defaŭltan finpunkton (la frambufa kapablo estas instalita nur
  por la starta ŝelo `1` se frambufo ekzistas).
- La morto de procezo forigas ĝiajn mapadojn, fermas ĝiajn tenilojn kaj, se ĝi
  estis posedanto de kunhava objekto, revokas tiun objekton. Frambufo restas
  kerna posedaĵo; se la mortinta procezo estis la `mapanto`, la fiksado
  liberiĝas.

## 5. K1 — vivociklo kaj invariantoj

Unu kunhava objekto havas:

- posedanton (`ProcezaId`, fiksita ĉe kreado);
- logikan grandecon kaj kontiguajn, nuligitajn paĝkadrojn;
- referenckalkulon de teniloj;
- aron da mapadoj `{procezo, tenilo, bazo, grando, permesoj}`.

Invariantoj:

1. **Neniu mapado sen tenilo.** `SYS_MAPI_KUNHAVAN` postulas validan tenilon en
   la nuna procezo; `SYS_FERMI` malmapas antaŭ ol fermi.
2. **Neniu rajta pligrandigo.** `DONI` kaj `MAPI` nur malpliiĝas; `REVOKI` ne
   transdoniĝas por kunhava memoro.
3. **Unu mapado por tenilo por procezo.** Dua mapo → `-17`.
4. **Posedanto regas la vivon.** `FERMI` de la lasta posedanta tenilo aŭ
   posedanta morto revokas eĉ kun fremdaj teniloj.
5. **Neniu uzo post liberigo.** Revoko malmapas ĉiujn mapadojn antaŭ ol liberigi
   kadrojn; malnova adreso kaŭzas `#PF`, malnova tenilo `-9`.
6. **Neniu datumfluo.** Nova objekto estas nuligita; liberigitaj kadroj
   nuligitaj antaŭ reuzo.
7. **Neniu ekstera skribo.** Mapada longo estas la rondigita objekta grando;
   mapo estas protektita per `UZANTA_LEGA` aŭ `UZANTA_DATUMOJ` laŭ la peto.
8. **Generacio.** Revokita aŭ fermita fendo ricevas novan generacion; malnova
   `Tenilo` restas malvalida.

Grandoj kaj limoj:

```text
KADRA_GRANDO              = 4096
MAKSA_KUNHAVA_GRANDO      = 64 MiB
MAKSAJ_KUNHAVAJ           = 64
MAKSAJ_KAPABLOJ           = 128
MAKSAJ_MAPOJ_PO_PROCEZO   = 80
MAKSAJ_MAPOJ              = 640
Tenilo::MAKSA_INDEKSO     = 127
KUNHAVA_BAZO              = 0x0000_0010_0000_0000  (64 GiB)
KUNHAVA_FINO              = 0x0000_0020_0000_0000  (128 GiB)
FRAMBUFA_BAZO             = KUNHAVA_FINO           (128 GiB)
FRAMBUFA_LIMGRANDO        = 64 MiB
```

La areo estas interna; la vokanto uzu la raportitan `bazo`-n kaj neniam fiksu
adreson.

## 6. K2 — frambufa kapablo

1. La frambufa objektkapablo (`TIPO_FRAMBUFO`, objekto `0`) estas instalita de
   la kerno en fendon `1` de la starta ŝelo: procezo `1` (`ŝelo`,
   `REĜIMO_ŜELO`) ricevas ĝin per `ik::instalu_objekton_en(id, 1,
   TIPO_FRAMBUFO, 0, Permesoj::KUNHAVAJ)` nur se `frambufa_fizika_informo()`
   ekzistas. La tenilo estas `KOMENCA_FRAMBUFA_TENILO = 0x101`. Ne ekzistas
   `REĜIMO_SESIO`; la startaj reĝimoj estas la ekzistantaj `2`–`7`.
2. La ŝelo povas transdoni la frambufan kapablon al la kompozitoro per
   `SYS_DONI` (kaj fermi sian propran tenilon); `REVOKI` ne estas transdonebla
   por frambufo. Nova procezo per `SYS_LANĜI` ne heredigas frambufan kapablon.
3. `SYS_FRAMBUF` postulas tenilon kun `KUNHAVAJ` (`LEGA | SKRIBA`). Nevalida aŭ
   ne-frambufa tenilo → `-9`; finpunkta aŭ kunhava tenilo → `-9` (laŭ
   `objekta_kapablo` kun postulata `TIPO_FRAMBUFO`); malĝusta permesaro → `-1`
   aŭ `-13`.
4. Unu mapanto samtempe (`mapanto`). La mapado estas `NX`, uzanta kaj:
   - `x86_64`: `SKRIBA_SENKAŜE` (PCD) kun `uzanta: true`;
   - `arm64`: `UZANTA_DATUMOJ` kun `uzanta: true`.
5. `FrambufaInformo.bazo` estas la virtuala bazo `FRAMBUFA_BAZO = 128 GiB`; la
   fizika frambufa adreso neniam transdonatas al Ring 3.
6. La geometrio venas el la praŝargilo kaj estas la nura reĝimo de ĉi tiu ABI;
   `SYS_FRAMBUF_AGORDI` restas ekster ABI 3.
7. La frambufa objekto restas kerna posedaĵo: `FERMI` kaj proceza morto nur
   forigas mapadojn kaj kapablojn, neniam liberigas la frambufon.

### 6.8 Kapabla startigo por H2 (propono, ne efektivigita)

La **reala** starta vojo de ĉi tiu versio uzas `SYS_LANĜI`,
`SYS_KREI_FINPUNKTON`, `SYS_DONI`, `SYS_SENDI` kaj `SYS_FERMI`; neniu nova
sistemvoko estas bezonata por transdoni kapablojn:

- ĉiu registrita fadeno ricevas sian defaŭltan finpunktan kapablon en fendo `0`
  (`KOMENCA_TENILO = 0x100`, permesoj `PLENAJ`);
- la ŝelo ricevas la frambufan kapablon en fendo `1`
  (`KOMENCA_FRAMBUFA_TENILO = 0x101`) kiam frambufo ekzistas; aliaj procezoj ne
  ricevas frambufan kapablon, krom se ili ricevas ĝin per `SYS_DONI`;
- `SYS_LANĜI` krevas **novan** procezon (reĝimo `REĜIMO_EXEC`) kun nur la
  defaŭlta finpunkto; heredo de kunhavaj aŭ frambufaj kapabloj ne ekzistas.

La sekvanta protokolo estas **propono de la originala ABI-3-dokumento (0.10.0)
por la estonta H2-laboro** (kunhava kompozitoro kaj fenestraj aplikaĵoj). Ĝi
**ne estas parto de la efektivigita kontrakto**: la mesaĝtipo `0x4832_5354` kaj
la suba 16-bajta startiga kargo ne aperas en iu ajn fontkodo de Mikerno aŭ
Horizonto, nek en [`HORIZONTO.md`](../../horizonto/docs/HORIZONTO.md) aŭ
[`KONTRAKTOJ.md`](../../horizonto/docs/KONTRAKTOJ.md).

Se plia procezo bezonas pliajn kapablojn, la gepatra procezo kreas apartan
startigan finpunkton kun `SENDI`, donas `RICEVI` al la nova procezo per
`SYS_DONI`, kaj sendas la necesajn 32-bitajn tenilojn en la startiga mesaĝo.
La gepatro kontrolas ĉiun eraron; ĉe malsukceso ĝi fermas siajn novajn
kapablojn kaj mortigas la infanon. La infano ne uzas tenilon antaŭ ol ricevi
kaj validigi la startigan mesaĝon.

Proponita startiga mesaĝo sur la ekzistantan `Mesago`-aranĝon: `tipo =
0x4832_5354`, `longo = 16`, kaj 16 datumaj bajtoj en little-endian ordo:

| Deŝovo | Grando | Kampo |
| --- | --- | --- |
| 0 | 2 | startiga protokola versio (`1`) |
| 2 | 2 | rolo (`1` = kompozitoro, `2` = fenestra aplikaĵo) |
| 4 | 4 | plena tenila nombro de la datumkapablo |
| 8 | 4 | fenestra indekso (`0` por kompozitoro) |
| 12 | 4 | fenestra generacio (`0` por kompozitoro) |

La mesaĝtipo kaj la startiga protokola versio estos Horizonto-kontraktoj, ne
novaj sistemvokoj; ili ankoraŭ ne estas fiksitaj en la fontkodo. La reguloj
«nekonata versio aŭ rolo estas rifuzata» kaj «nevalidaj rezervitaj fenestraj
identigiloj estas eraro» estas parto de tiu propono, ne de la efektivigita
kontrakto.

La teniloj `0x100` kaj `0x101` estas la unuaj generacioj. Se fendo antaŭe estis
uzita en la sama procezo, la starta konvencio ne rajtas supozi generacion `1`;
la gepatro sendas la plenan 32-bitan tenilon en la mesaĝo. La preciza asignordo
de pliaj datumaj teniloj estas parto de la startiga mesaĝo, ne kaŝita supozo de
la infano.

## 7. K3 kaj K8 — minimuma akcepto

### K3 — Ring 3-paneo

- Sur `x86_64`, `interrompo/mod.rs` (`escepto_speco`) klasifikas kvin esceptojn
  kiel Ring 3-isolendaj: `PaĝaEraro` (`#PF`), `ProtektaEraro` (`#GP`),
  `DividaEraro` (`#DE`), `TrooEraro` (`#OF`) kaj `NevalidaInstrukcio` (`#UD`).
  El Ring 3 ĉiu el la kvin vokas nur `planisto::morti()` por la kulpa procezo;
  la kerno, la ŝelo kaj la ceteraj procezoj restas vivaj. La samaj vektoroj el
  Ring 0 restas fatalaj.
- La morto liberigas la kapablojn, la mapadojn kaj la referencojn al kunhavaj
  objektoj; la kerno revokas la posedatajn objektojn.
- `SYS_PROCEZOJ` aŭ `SYS_RESURSOJ` ne montras la detruitan procezon post la
  purigo (la nuna mortvojo tuj forprenas ĝin el la proceza tabelo; vidu §3.5).
- La isolado de la kvin esceptoj estas efektivigita en la kerno; `horizonto`
  tamen ne testas ilin ĉiujn: la ekzistaj QEMU-scenaroj nur kaŭzas `#PF`
  (legado de la mankanta sekreta paĝo) kaj `#UD` (`ud2` sur `x86_64`, `udf #0`
  sur `arm64`). Por `#GP`, `#DE` kaj `#OF` ne ekzistas QEMU-scenario, kaj ne
  ekzistas aparta ABI 3-QEMU-scenario. Tial la K3-kriterio estas kovrita de la
  kerna kodo kaj de la arkitektura provkodaro, ne de plena QEMU-akcepto.

K3 ne bezonas novan vokon; la ekzistanta `REĜIMO_NEVALIDA` kaj la Ring
3-escepta traktilo estas la bazo.

### K8 — resursoj

- `SYS_RESURSOJ` redonas unu plenan rekordon por ĉiu viva procezo.
- `privata_bajtoj` kaj `kunhavaj_bajtoj` kongruas kun la formuloj de §3.5 kaj
  ekskluzivas respektive inkluzivas kunhavajn surfacojn laŭ tiu priskribo.
- `kapabloj` kaj `finpunktoj` malpliiĝas post `FERMI`, `REVOKI` kaj proceza
  morto.
- La bufro estas kontrolata kiel skribebla uzanta regiono; tro malgranda bufro
  redonas nur tiom da rekordoj, kiom eniras, aŭ `-1` se ĝi ne entenas eĉ unu.

## 8. Erar-kodoj

| Kodo | Nomo | Uzo en ABI 3 |
| --- | --- | --- |
| `-1` | `MALĜUSTA_ARG` | malĝusta grando, permesoj, montrilo, ne-nula rezervita argumento aŭ mankanta permeso en `DONI`/`REVOKI` |
| `-3` | `NEVALIDA_CELLOKO` | `DONI` al nevalida cel-identigilo (`0` aŭ `>= MAKSAJ_PROCEZOJ`), inkluzive kiam la kapablotabelo de la celo mankas |
| `-9` | `NEVALIDA_TENILO` | nevalida, fermita, revokita aŭ malĝusta-speca tenilo |
| `-12` | `NENIU_MEMORO` | neniuj kontiguaj kadroj, mankanta fizika objekto-bazo aŭ malsukcesa paĝmapado de frambufo |
| `-13` | `NEPERMITITA` | mankanta rajto aŭ malĝusta permesaro en `MAPI_KUNHAVAN`/`FRAMBUF`, fremda frambufa `mapanto`, aŭ frambufa agordo mankas |
| `-17` | `NE_TROVITA` | jam mapita tenilo, ne mapita tenilo, aŭ malsukcesa paĝmapado de `MAPI_KUNHAVAN` |
| `-28` | `TABELO_PLENA` | kapabla, objekta aŭ mapada tabelo plena |

`-12` (`NENIU_MEMORO`) estas la sola erar-kodo, kiun ABI 3 aldonis al
`libmikerno`; `-1`, `-3`, `-9`, `-13`, `-17` kaj `-28` konservas siajn
ekzistantajn signifojn kaj etendiĝas al la novaj objektoj.

## 9. Efektivigo

- `libmikerno`:
  - `syscall.rs`: `ABI_VERSIO = 3`, la kvin novaj numeroj `21`–`25`, la nova
    erar-kodo `NENIU_MEMORO = -12`, la maldikaj envolvaĵoj `krei_kunhavon`,
    `mapi_kunhavon`, `malmapi`, `frambuf` kaj `resursoj`;
  - `kapablo.rs`: `LEGA`, `SKRIBA`, `KUNHAVAJ`, `MAKSA_INDEKSO = 127`,
    `KOMENCA_FRAMBUFA_TENILO`, `el_bitoj` kun la novaj bitoj;
  - `registro.rs`: `KunhavaMapo` (16 B), `FrambufaInformo` (24 B),
    `ResursaRekordo` (40 B), plus la ekzistantaj `Dosierero` (72 B) kaj
    `ProcezoRekordo` (104 B), kun kompiltempaj grandasertoj;
  - `starto.rs`: la ekzistantaj `REĜIMO_*` konstantoj (`2`–`7`), sen
    `REĜIMO_SESIO`.
- `kernologiko/src/abi.rs`: host-testoj pri `Tenilo` (4 B, aliniiĝo 4),
  `Mesago` (96 B), `ABI_VERSIO == 3` kaj la sinsekvaj unikaj numeroj `1`–`25`.
- Kerno:
  - `kerno/sistemvoko.rs`: la vokoj `21`–`25` kaj iliaj argumentaj respektivaj
    erar-kontroloj;
  - `kerno/kunhava.rs`: kunhavaj objektoj, mapada tabelo, `revoki_objekton`,
    `purigi_procezon`, frambufa stato, `agordi_frambufon`, `mapi_frambufon`,
    `liberigi_frambufan_mapadon`, kaj host-testo
    `virtualaj_fenestroj_ne_interkovras`;
  - `kerno/ik.rs`: objektkapabloj, `instalu_objekton`, `objekta_kapablo`,
    `doni`/`fermi`/`revoki` etenditaj por objektaj kapabloj, nombradoj por
    resursoj;
  - `arkitekturo/x86_64/pagado.rs` kaj `arkitekturo/arm64/pagado.rs`: uzantaj
    mapadoj por kunhava memoro; `kerno/mod.rs`: frambufa objekto en fendo `1`
    de procezo `1`;
  - `interrompo/mod.rs`: la kvin Ring 3-isolendaj esceptoj.
- Dokumentaro:
  - `README.md`: referenca tabelo de ABI 2 kaj ABI 3, erar-kodoj, grandoj;
  - `docs/VORTARO.md`: ABI 3, permesoj, objektkapabloj, resursoj, startaj
    reĝimoj;
  - `docs/MEJLOSTONOJ.md`: M22 kaj la efektiviga stato.

## 10. Pruvoj kaj testoj

- Kani: la deponejo havas 52 `#[kani::proof]`-pruvojn (20 en `ik.rs`, 9 en
  `planisto.rs`, 6 en `kadro.rs`, 8 en `x86_64/pagado.rs`, 5 en
  `vekotemporizilo.rs`, 3 en `arkitekturo/komuna.rs`, 1 en
  `interrompo/mod.rs`). **`kunhava.rs` ne havas `#[kani::proof]`**; do ne
  ekzistas formala pruvo por la kunhava vivociklo, frambufa mapado aŭ resursa
  kalkulo.
- Host-testoj: la novaj strukturoj grandasertas kompiltempe en
  `libmikerno/src/registro.rs` (16/24/40 B; ekzistantaj 72/104 B) kaj `Tenilo`
  en `kapablo.rs` (4 B, aliniiĝo 4). `kernologiko::abi` havas du host-testojn:
  ili asertas `Tenilo` 4 B/aliniiĝo 4, `Mesago` 96 B, `ABI_VERSIO == 3` kaj ke
  la numeroj `1`–`25` estas sinsekvaj kaj unikaj; ili ne asertas 16/24/40 B mem.
  `kunhava.rs` aldonas la host-teston `virtualaj_fenestroj_ne_interkovras`
  pri la regionoj 64 GiB/128 GiB, la 640 mapadfenestroj kaj
  `FRAMBUFA_BAZO + 64 MiB <= UZANTA_FINO`.
- QEMU: `horizonto/src/main.rs` ankoraŭ uzas la ekzistantajn ABI 2-scenarojn
  (inkluzive la izoladan provon); ne ekzistas aparta ABI 3-QEMU-scenaro en ĉi
  tiu versio. Tial ne rajtas aserti, ke la ABI 3-vokoj aŭ K3/K8 estis pruvitaj
  en QEMU per `horizonto`.
- `tools/dokumentaro.sh --kontroli` kontrolas la 25 sistemvokojn kontraŭ
  `README.md` kaj `docs/VORTARO.md` kaj la 52 Kani-pruvojn kontraŭ la
  pruvokatalogo; `tools/versio.sh --kontroli` kontrolas la dokumentan version.

## 11. Malfermitaj decidoj (ne parto de la minimumo)

- Ĉu `SYS_FRAMBUF_AGORDI` venos en pli posta ABI-versio.
- Ĉu la kunhava areo estos fiksa aŭ hazardigita (KASLR) en estonta versio.
- Ĉu H2 bezonas pli ol 64 kunhavajn objektojn aŭ pli ol 128 kapablofendojn;
  la nuna limo estas minimumo por unu eliga surfaco kaj 64 fenestraj surfacoj.
- La preciza formo de la D01/K03 revizio en Lumo; ĝi restas aparta antaŭkondiĉo.
- Ĉu K1/K2/K8 ricevos formalajn Kani-pruvojn kaj ABI 3-QEMU-scenaron en
  `horizonto`; ili ne estas parto de ĉi tiu efektivigo.
- Kiam M21 (SMP) estos efektivigita, la kunhavaj mapadoj, malmapadoj, revokoj
  kaj frambufa stato devos fariĝi SMP-sekuraj; ĝis tiam la kerno restas
  unuprocesora.
