# ABI 3 — minimuma kontrakto por K1, K2 kaj K8

> **Stato:** propono, 2026-11-28. Ne efektivigita.
>
> `ABI 2` restas la publikigita kaj frostigita ABI de `v1.0.0`. Ĉi tiu
> dokumento fiksas la minimuman formon de `ABI 3`, kiun Horizonto H2 bezonas
> por K1 (kunhava memoro), K2 (frambufa kapablo) kaj K8 (resursoj). La
> efektivigo, pruvoj kaj la ĝisdatigo de la referenca tabelo venas en aparta
> mejloŝtono.

Normaj fontoj: [`README.md`](../README.md) §«Referenca tabelo de ABI 2»,
[`MEJLOSTONOJ.md`](MEJLOSTONOJ.md), Horizonto
[`HORIZONTO.md`](../../horizonto/docs/HORIZONTO.md) §7 kaj
[`KONTRAKTOJ.md`](../../horizonto/docs/KONTRAKTOJ.md) §6.

---

## 1. Celo kaj limo

`ABI 3` estas **aldona** por la dudek ekzistantaj vokoj: la numeroj `1`–`20`,
iliaj argumentoj, rezultoj kaj erar-kodoj restas senŝanĝaj. La novaj vokoj
estas `21`–`25`. La sola nova erar-kodo estas `-12` (`NENIU_MEMORO`).

La kontrakto priskribas nur tion, kion H2 bezonas:

- krei, mapi, fermi kaj revoki kunhavan memorobjekton;
- ricevi la frambufan kapablon, mapi la frambufon kaj legi ĝian geometrion;
- legi procezajn kaj resursajn nombrojn por D09/D10;
- la minimuman konduton de Ring 3-paneo (K3).

Ne en la kontrakto: reĝima agordo de la frambufo, `virtio-gpu`, dinamika
ligilo, `fork`/COW, enigaj eventoj kaj dosierujaj kapabloj. Tiuj restas
apartaj petoj aŭ postaj ABI-versioj.

## 2. Versia strategio

1. `ABI_VERSIO` fariĝas `3` nur kiam la unua voko `21`–`25` efektiviĝas.
   `libmikerno` kaj la kerno estas publikigataj kune; ne ekzistas miksita
   ABI-garantio.
2. La vokoj `1`–`20` konservas siajn numerojn, argumentojn, rezultojn kaj
   erar-kodojn. Ili estas tamen rekompilataj kontraŭ la nova `libmikerno`, ĉar
   la kapabla tabelo pligrandiĝas; ne ekzistas miksita ABI-garantio.
3. `Tenilo` restas 32-bita (8 bitoj da indekso, 24 bitoj da generacio).
   `Permesoj` restas 8-bita. La kapabla tabelo pligrandiĝas de 16 al 128
   fendoj; `Tenilo::MAKSA_INDEKSO` fariĝas `127`. La komenca tenilo restas
   `0x100` (indekso `0`, generacio `1`).
4. La frambufa tenilo de la sesio estas fenda `1`: `KOMENCA_FRAMBUFA_TENILO`
   estas `0x101` (indekso `1`, generacio `1`).
5. Horizonto raportas `MIKERNO_ABI = 2` en H1 kaj ŝanĝas al `3` nur en H2,
   kiam la unua nova voko efektiviĝas. `libhorizonto` ne antaŭe reklamas
   kapablon de ABI 3.
6. La kapabloj estas startigitaj per la ekzistanta `SYS_DONI` kaj IPC; ABI 3
   ne aldonas specialan procezlanĉan vokon. La fiksa H2-interkonsento estas
   en §6.8.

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

`grando` estas la logika grandeco en bajtoj. La kerno rondigas ĝin supren al
`KADRA_GRANDO` (4 KiB). La objekto estas **nuligita** kaj fizike kontinua.

- `grando == 0` aŭ `grando > MAKSA_KUNHAVA_GRANDO` → `-1`.
- `MAKSA_KUNHAVA_GRANDO = 64 MiB` (4096 × 4096 × 4; D04).
- `permesoj` devas esti `LEGA` aŭ `LEGA | SKRIBA`. `SKRIBA` sola, `0` aŭ nekonata
  bito → `-1`.
- La kreinto ricevas la petitajn bitojn kaj **ĉiam** `REVOKI` en sia propra
  kapablo. `REVOKI` ne estas transdonebla por kunhava memoro (vidu §4.2).
- La objekto havas posedanton: la kreinta procezo. Ĝia morto revokas la
  objekton eĉ se aliaj procezoj ankoraŭ havas tenilojn (D06).
- Kalkulado: maksimume `MAKSAJ_KUNHAVAJ = 64` objektoj. Elĉerpiĝo → `-28`.
- Neniu fizika kadro havebla aŭ la kontigua intervalo ne ekzistas → `-12`.

Sukceso redonas `Tenilo`; ĝi estas la sola eligo. La reala mapada longo
aperas ĉe `SYS_MAPI_KUNHAVAN`.

### 3.2 `SYS_MAPI_KUNHAVAN` (22)

Mapas la objekton en la nunan procezon kaj redonas la virtualan bazan adreson.

- `permesoj` devas esti ne-malplena subaro de `LEGA | SKRIBA`, kaj subaro de la
  permesoj de la tenilo. `SKRIBA` postulas `LEGA`.
- Unu mapado por unu tenilo en unu procezo. Dua mapo de la sama tenilo → `-17`.
- La kerno elektas paĝ-aliniiĝintan adreson en la rezervita kunhava areo
  `[KUNHAVA_BAZO, KUNHAVA_FINO)`; la vokanto **ne** fiksas adreson. La areo
  estas aparta de la bildo, stako, kupo kaj sekreta paĝo.
- La mapado estas uzanta, neplenumebla (`NX`) kaj kaŝebla. Nurlegado estas la
  implicita valoro sen `SKRIBA`.
- `eligo` montras al skribebla `KunhavaMapo` (16 bajtoj):

```rust
#[repr(C)]
pub struct KunhavaMapo {
    pub bazo: u64,   // virtuala, paĝ-aliniiĝinta
    pub grando: u64, // mapada longo, oblo de 4 KiB
}
```

- `eligo` nevalida aŭ ne skribebla → `-1`.
- Tenilo nevalida aŭ revokita → `-9`.
- Tenilo estas finpunkto aŭ frambufo → `-13`.
- Mankas permeso aŭ `SKRIBA` sen `LEGA` → `-13`.
- Mapada tabelo plena → `-28`.
- Neniu paĝtabela kadro → `-12`.

La mapado ne posedas la fizikajn kadrojn. La objekto restas viva ĝis la
posedanto revokas ĝin aŭ fermas sian lastan tenilon; fermo de lasta fremda
tenilo simple forigas tiun referencon.

### 3.3 `SYS_MALMAPI` (23)

Malmapas la mapadon de `tenilo` en la nuna procezo. La tenilo restas valida.

- Ne-nulaj `rsi`, `rdx`, `r10` → `-1`.
- Tenilo nevalida → `-9`.
- La tenilo ne havas mapadon en ĉi tiu procezo → `-17`.

`SYS_MALMAPI` ne liberigas la objekton. Por fini la vivon: `SYS_FERMI` (posedanto
malfermas sian lastan tenilon) aŭ `SYS_REVOKI`.

### 3.4 `SYS_FRAMBUF` (24)

Mapas la frambufon en la nunan procezon kaj plenigas la geometrion.

- `permesoj` devas esti ekzakte `LEGA | SKRIBA`. Ĉiu alia valoro → `-1` aŭ `-13`.
- `eligo` montras al skribebla `FrambufaInformo` (24 bajtoj):

```rust
#[repr(C)]
pub struct FrambufaInformo {
    pub bazo: u64,              // virtuala mapada adreso, ne fizika
    pub larĝo: u32,
    pub alto: u32,
    pub paŝo: u32,              // bajtoj po vico
    pub bitoj_po_pikselo: u8,   // 32
    pub ruĝa: u8,               // deŝovo de la ruĝa kanalo
    pub verda: u8,
    pub blua: u8,
}
```

- La mapada longo estas `paŝo × alto`, rondigita supren al 4 KiB.
- La kerno elektas la virtualan adreson en la sama rezervita areo kiel
  `SYS_MAPI_KUNHAVAN`; la vokanto ne fiksas ĝin.
- `bazo` estas la virtuala adreso; la fizika frambufa adreso neniam
  transdonatas al Ring 3.
- Unu mapanto samtempe. La unua sukcesa `SYS_FRAMBUF` fiksas la posedanton de
  la mapado (`mapanto`) nur post kiam la mapado sukcesis. Alia procezo → `-13`.
  La fiksado liberiĝas kiam la procezo mortas aŭ fermas sian lastan frambufan
  tenilon; simpla `MALMAPI` ne liberigas ĝin, do la sama procezo povas remapi.
- Sur `x86_64` la mapado estas nekaŝebla (PCD, `SKRIBA_SENKAŜE`); sur `arm64`
  ĝi estas normala RAM-mapado. Ambaŭ estas `NX` kaj uzantaj.
- La frambufo devas havi paĝ-aliniiĝintan fizikan bazon; alie la kerno ne
  instalas la frambufan kapablon kaj raportas tion en la praŝarĝa protokolo.
- Tenilo nevalida → `-9`; malĝusta objekta speco → `-13`; jam mapita de la sama
  procezo → `-17`; mapada tabelo plena → `-28`; paĝtabela kadro mankas → `-12`.

`SYS_FRAMBUF` **ne** ŝanĝas la reĝimon. H2 uzas la reĝimon, kiun la praŝargilo
jam agordis. `SYS_FRAMBUF_AGORDI` ne ekzistas en ABI 3.

### 3.5 `SYS_RESURSOJ` (25)

Kopias `ResursaRekordo`-n por ĉiu viva procezo, same kiel `SYS_PROCEZOJ` kopias
`ProcezoRekordo`-n.

```rust
#[repr(C)]
pub struct ResursaRekordo {
    pub pid: u64,
    pub stato: u8,          // STATO_PRETA, STATO_KURANTA, STATO_MORTINTA
    pub rezervita0: [u8; 7],
    pub privata_bajtoj: u64, // bildo + stako + kupo + privataj mapoj
    pub kunhavaj_bajtoj: u64, // unikaj kunhavaj objektoj mapitaj de la procezo
    pub kapabloj: u32,       // uzataj kapablofendoj
    pub finpunktoj: u32,     // aktivaj finpunktoj posedataj de la procezo
}
```

- `privata_bajtoj` ekskluzivas kunhavajn surfacojn kaj la frambufon.
  Paĝtabelaj kadroj ne estas kalkulataj.
- `kunhavaj_bajtoj` sumas la logikajn grandojn de la objektoj mapitaj de la
  procezo; objekto nombratas unufoje por procezo.
- `eligo` devas esti skribebla; `grando` estas bajtoj. La voko kopias tiom da
  plenaj rekordoj, kiom eniras, kaj redonas tiun nombron. `grando` tro malgranda
  por unu rekordo aŭ nevalida montrilo → `-1`.
- Mortinta procezo restas videbla kun `STATO_MORTINTA` almenaŭ ĝis la sekva
  planista ciklo; la sesio povas uzi tion por D09.

## 4. Ŝanĝoj al la ekzistantaj vokoj

### 4.1 `Permesoj`

`Permesoj` ricevas du novajn bitojn:

```rust
pub const LEGA: Self = Self(8);
pub const SKRIBA: Self = Self(16);
pub const KUNHAVAJ: Self = Self(8 | 16);
```

`PLENAJ` restas `SENDI | RICEVI | REVOKI` (`7`). `el_bitoj` akceptas la konatajn
bitojn `1`, `2`, `4`, `8` kaj `16`; ĉiu alia bito estas `None`.
`SYS_KREI_FINPUNKTON` akceptas nur la finpunktajn bitojn (`1`, `2`, `4`);
`LEGA` aŭ `SKRIBA` tie → `-1`.

### 4.2 `SYS_DONI`

`SYS_DONI` transdonas kapablon de iu ajn speco. La petitaj permesoj devas esti
ne-malplena subaro de la fontaj; la fonta tenilo restas valida. Sukceso redonas
la novan `Tenilo`-n en la celo.

- Por kunhava memoro oni povas transdoni nur `LEGA` kaj `SKRIBA`; `SKRIBA`
  postulas `LEGA`. `REVOKI` en la peto → `-13`; la revoka rajto restas ĉe la
  posedanto.
- Por frambufo oni povas transdoni `LEGA` kaj `SKRIBA`; `REVOKI` → `-13`.
- Por finpunkto la petitaj bitoj restas `SENDI`, `RICEVI` kaj `REVOKI`;
  `LEGA` aŭ `SKRIBA` tie → `-1`.
- La celo devas esti viva kaj havi liberan fendon; alie `-3` aŭ `-28`.
- La sendinto devas sendi la redonitan numeron al la celo per mesaĝo; la kerno
  ne faras tion aŭtomate.

### 4.3 `SYS_FERMI`

`SYS_FERMI` fermas unu lokan fendon.

- Kunhava memoro: forigas la mapadon de la nuna procezo, se ekzistas. Se la
  nuna procezo estas la posedanto kaj ĉi tio estis ĝia lasta tenilo por la
  objekto, la objekto revokiĝas (ĉiuj mapadoj kaj teniloj malaperas). Alie la
  objekto restas viva.
- Frambufo: forigas la mapadon de la nuna procezo. Se tio estis la lasta
  frambufa tenilo de la procezo, la `mapanto`-fiksado liberiĝas. La frambufa
  objekto restas kerna posedaĵo.
- Finpunkto: senŝanĝa (C14).

### 4.4 `SYS_REVOKI`

- Kunhava memoro: nur la posedanto rajtas revoki. La voko malmapas ĉiujn
  mapadojn, malvalidigas ĉiujn tenilojn kaj liberigas la fizikajn kadrojn.
  Ne-posedanto → `-13`.
- Frambufo: ne revokebla de uzantlando → `-13`.
- Finpunkto: senŝanĝa.

### 4.5 `SYS_EXEC`, `SYS_LANĜI`, `SYS_MORTIGI`

- `SYS_EXEC` detruas la malnovan adresspacon: ĉiuj kunhavaj kaj frambufaj
  mapadoj malaperas. La kapabloj restas en la tabelo; posedanto de kunhava
  objekto devas revoki aŭ fermi ĝin antaŭe, alie la objekto restas viva sen
  mapado.
- `SYS_LANĜI` ne heredigas kunhavajn aŭ frambufajn kapablojn; la nova procezo
  ricevas nur la defaŭltan finpunkton.
- La morto de procezo forigas ĝiajn mapadojn, fermas ĝiajn tenilojn kaj, se ĝi
  estis posedanto de kunhava objekto, revokas tiun objekton (D06). Frambufo
  restas kerna posedaĵo; se la mortinta procezo estis la `mapanto`, la fiksado
  liberiĝas.

## 5. K1 — vivociklo kaj invariantoj

Unu kunhava objekto havas:

- posedanton (`ProcezaId`, fiksita ĉe kreado);
- logikan grandecon kaj kontiguajn, nuligitajn kadrojn;
- referenckalkulon de teniloj;
- aron da mapadoj `{procezo, tenilo, bazo, grando, permesoj}`.

Invariantoj:

1. **Neniu mapado sen tenilo.** `SYS_MAPI_KUNHAVAN` postulas validan tenilon en
   la nuna procezo; `SYS_FERMI` malmapas antaŭ ol fermi.
2. **Neniu rajta pligrandigo.** `DONI` kaj `MAPI` nur malpliiĝas; `REVOKI` ne
   transdoniĝas por kunhava memoro.
3. **Unu mapado por tenilo por procezo.** Dua mapo → `-17`.
4. **Posedanto regas la vivon.** `REVOKI` aŭ posedanta morto revokas eĉ kun
   fremdaj teniloj. Fermo de la lasta posedanta tenilo same revokas.
5. **Neniu uzo post liberigo.** Revoko malmapas ĉiujn mapadojn antaŭ ol liberigi
   kadrojn; malnova adreso kaŭzas `#PF`, malnova tenilo `-9`.
6. **Neniu datumfluo.** Nova objekto estas nuligita; liberigitaj kadroj estas
   nuligitaj antaŭ reuzo.
7. **Neniu ekstera skribo.** Mapada longo estas la rondigita objekta grando;
   skribo preter ĝi kaŭzas `#PF` (D04/D07).
8. **Generacio.** Revokita aŭ fermita fendo ricevas novan generacion; malnova
   `Tenilo` restas malvalida.

Grandoj kaj limoj:

```text
KADRA_GRANDO              = 4096
MAKSA_KUNHAVA_GRANDO      = 64 MiB
MAKSAJ_KUNHAVAJ           = 64
MAKSAJ_KAPABLOJ           = 128
MAKSAJ_MAPOJ_PO_PROCEZO   = 80
Tenilo::MAKSA_INDEKSO     = 127
KUNHAVA_BAZO              = 0x0000_0010_0000_0000  (64 GiB)
KUNHAVA_FINO              = 0x0000_0020_0000_0000  (128 GiB)
```

La areo estas interna; la vokanto uzu la redonitan `bazo`-n kaj neniam fiksu
adreson.

## 6. K2 — frambufa kapablo

1. La praŝarĝa Ring 3-procezo, kiun la kerno eniras kun `REĜIMO_SESIO` (nova
   valoro `8`), ricevas la frambufan kapablon en fenda `1`, kun
   `LEGA | SKRIBA`. `KOMENCA_FRAMBUFA_TENILO = 0x101`. `REVOKI` ne estas
   donata por frambufo.
2. Nur unu tia procezo ekzistas. `SYS_LANĜI` ne transdonas `REĜIMO_SESIO`; ĝi
   eniras la novan procezon per `REĜIMO_EXEC`. La frambufa kapablo ne
   herediĝas al `SYS_LANĜI`-procezoj.
3. La sesio transdonas `LEGA | SKRIBA` al la kompozitoro per `SYS_DONI` kaj
   fermas sian propran tenilon. Post tio nur la kompozitoro havas la kapablon.
   La sesio **neniam** donas la frambufan kapablon al aplikaĵo (D08).
4. `SYS_FRAMBUF` postulas frambufan tenilon kun `LEGA | SKRIBA`. Aplikaĵo sen
   tiu kapablo ricevas `-9`; finpunkta aŭ kunhava tenilo ricevas `-13`.
5. Unu mapanto samtempe (`mapanto`). La mapado estas `NX`, uzanta kaj:
   - `x86_64`: `SKRIBA_SENKAŜE` (PCD);
   - `arm64`: normala RAM-mapado.
6. La geometrio venas el la praŝargilo kaj estas la nura reĝimo de H2. Reĝima
   agordo (`SYS_FRAMBUF_AGORDI`) restas ekster ABI 3.
7. La frambufa objekto restas kerna posedaĵo: `FERMI` kaj proceza morto nur
   forigas mapadojn kaj kapablojn, neniam liberigas la MMIO/RAM-frambufon.
8. Aplikaĵo neniam rajtas ligi la frambufon per rekta aparataro, identa mapado
   aŭ `unsafe` (D08). La kapabla vojo estas la sola vojo.

### 6.8 Kapabla startigo por H2

La startigo uzas nur `SYS_LANĜI`, `SYS_KREI_FINPUNKTON`, `SYS_DONI`,
`SYS_SENDI` kaj `SYS_FERMI`; neniu nova sistemvoko estas bezonata.

1. Ĉiu nova Ring 3-procezo komenciĝas kun sia defaŭlta finpunkta kapablo en
   tenilo `0x100`. La sesio komenciĝas kun tiu tenilo kaj la frambufa kapablo
   en `0x101`.
2. La gepatra procezo kreas apartan startigan finpunkton kun `SENDI`, poste
   donas `RICEVI` al la nova procezo per `SYS_DONI`. Ĉar la nova procezo
   komenciĝas kun nur `0x100`, la riceva kapablo estas `0x101`.
3. La gepatro donas la bezonatan datuman kapablon post la startiga finpunkto.
   Ĝi ricevas tenilon `0x102`. La gepatro sendas ĝian plenan 32-bitan tenilon
   en la startiga mesaĝo per la startiga finpunkto.
4. Por la kompozitoro, la sesio donas la frambufan kapablon per
   `SYS_DONI`, sendas ĝian ricevitan tenilon en la startiga mesaĝo kaj fermas
   sian propran frambufan tenilon. La aplikaĵoj neniam ricevas frambufan
   kapablon.
5. Por aplikaĵo, la kompozitoro uzas la saman interkonsenton por doni nur la
   kapablon al ĝia propra surfaco. La startiga mesaĝo ankaŭ portas la fenestran
   identigilon kaj protokolan version.
6. Donado kaj startiga mesaĝo estas unu startiga transakcio: la gepatro
   kontrolas ĉiun eraron; ĉe malsukceso ĝi fermas siajn novajn kapablojn kaj
   mortigas la infanan procezon. La infano ne uzas tenilon antaŭ ol ricevi kaj
   validigi la startigan mesaĝon.

La startiga mesaĝo uzas la ekzistantan `Mesago`-aranĝon: `tipo =
0x4832_5354`, `longo = 16`, kaj 16 datumaj bajtoj en little-endian ordo:

| Deŝovo | Grando | Kampo |
| --- | --- | --- |
| 0 | 2 | startiga protokola versio (`1`) |
| 2 | 2 | rolo (`1` = kompozitoro, `2` = fenestra aplikaĵo) |
| 4 | 4 | plena tenila nombro de la datumkapablo |
| 8 | 4 | fenestra indekso (`0` por kompozitoro) |
| 12 | 4 | fenestra generacio (`0` por kompozitoro) |

La mesaĝtipo kaj la startiga protokola versio estas Horizonto-kontraktoj, ne
novaj sistemvokoj. Nekonata versio aŭ rolo estas rifuzata; nevalidaj rezervitaj
fenestraj identigiloj estas eraro.

La teniloj `0x100` kaj `0x101` estas la unuaj generacioj. Se fendo antaŭe
estis uzita en la sama procezo, la starta konvencio ne rajtas supozi
generacion `1`; la gepatro sendas la plenan 32-bitan tenilon en la mesaĝo.
La preciza asignordo de pliaj datumaj teniloj estas parto de la startiga
mesaĝo, ne kaŝita supozo de la infano.

## 7. K3 kaj K8 — minimuma akcepto

### K3 — Ring 3-paneo

- Ring 3-sinkrona escepto (`#PF`, `#GP`, `#UD`, `#DE`) finigas nur la pekan
  procezon; la kerno, la sesio kaj la kompozitoro restas vivaj.
- La morto liberigas la kapablojn, la mapadojn kaj la referencojn al kunhavaj
  objektoj; la kerno revokas la surfacojn, kiujn la procezo posedis.
- `SYS_PROCEZOJ` aŭ `SYS_RESURSOJ` montras `STATO_MORTINTA`; nova procezo povas
  starti.
- Ambaŭ arkoj trapasas la saman scenaron en QEMU.

K3 ne bezonas novan vokon. La ekzistanta `REĜIMO_NEVALIDA` kaj la Ring 3-escepta
traktilo estas la bazo; la akcepto etendiĝas al `#DE` kaj al la kunhava purigo.

### K8 — resursoj

- `SYS_RESURSOJ` redonas unu plenan rekordon por viva procezo, inkluzive de
  mortinta ĝis la purigo.
- `privata_bajtoj` kaj `kunhavaj_bajtoj` kongruas kun konataj testaj alokoj
  (± unu paĝo) kaj ekskluzivas respektive inkluzivas kunhavajn surfacojn laŭ
  §3.5.
- `kapabloj` kaj `finpunktoj` malpliiĝas post `FERMI`, `REVOKI` kaj proceza
  morto.
- La bufro estas kontrolata kiel skribebla uzanta regiono; tro malgranda bufro
  redonas nur tiom da rekordoj, kiom eniras.

## 8. Erar-kodoj

| Kodo | Nomo | Uzo en ABI 3 |
| --- | --- | --- |
| `-1` | `MALĜUSTA_ARG` | malĝusta grando, permesoj, montrilo aŭ ne-nula rezervita argumento |
| `-3` | `NEVALIDA_CELLOKO` | `DONI` al neekzistanta procezo |
| `-9` | `NEVALIDA_TENILO` | nevalida, fermita aŭ revokita tenilo |
| `-12` | `NENIU_MEMORO` | neniuj kontiguaj kadroj aŭ paĝtabela kadro |
| `-13` | `NEPERMITITA` | mankas rajto, malĝusta objekta speco, fremda posedanto, frambufa `REVOKI` |
| `-17` | `NE_TROVITA` | jam mapita aŭ ne mapita tenilo |
| `-28` | `TABELO_PLENA` | kapabla, objekta aŭ mapada tabelo plena |

`-12` estas la sola nova kodo. `-1`, `-3`, `-9`, `-13`, `-17` kaj `-28` konservas
siajn ekzistantajn signifojn kaj etendiĝas al la novaj objektoj.

## 9. Kio devas ŝanĝiĝi en la efektivigo

Ĉi tio estas la minimuma ŝanĝlisto por la sekva mejloŝtono; ĝi ne estas
efektivigita per ĉi tiu dokumento.

- `libmikerno`:
  - `ABI_VERSIO = 3`;
  - `syscall`: la kvin novaj numeroj kaj la erar-kodo `-12`;
  - `kapablo`: `LEGA`, `SKRIBA`, `KUNHAVAJ`, `MAKSA_INDEKSO = 127`,
    `KOMENCA_FRAMBUFA_TENILO`, `el_bitoj` kun la novaj bitoj;
  - `frambufo`: la publika `FrambufaInformo` (virtuala `bazo`);
  - `resurso`: `ResursaRekordo`;
  - `starto`: `REĜIMO_SESIO = 8`.
- `kernologiko/src/abi.rs`: la grandezoj de la novaj strukturoj, `ABI_VERSIO == 3`
  kaj la kontrolo de la numeroj `1`–`25`.
- Kerno:
  - kapabla tabelo kun objekta speco (`finpunkto`, `kunhava`, `frambufo`) kaj
    128 fendoj;
  - kunhava objekta tabelo, mapada tabelo kaj posedanta revoko;
  - `PaĝaTablo::malmapigi` aŭ ekvivalenta vojo; `detruu` ne liberigas fremdajn
    kunhavajn kadrojn;
  - frambufa kapablo en `REĜIMO_SESIO`, `mapanto`-fiksado kaj `SKRIBA_SENKAŜE`
    sur `x86_64`;
  - `SYS_RESURSOJ` kaj la kalkulo de privataj/kunhavaj bajtoj.
- Dokumentaro:
  - `README.md`: referenca tabelo de ABI 3 (la tabelo de ABI 2 restas);
  - `docs/VORTARO.md`: `ABI 3`, `kunhava memoro`, `frambufa kapablo`,
    `resursa rekordo`, `mapanto`;
  - `docs/MEJLOSTONOJ.md`: nova mejloŝtono por ABI 3 (post M21 aŭ aparte);
  - Horizonto `docs/KONTRAKTOJ.md` §6–§7 kaj `docs/HORIZONTO.md` §7.

## 10. Pruvoj kaj testoj por la efektivigo

- Kani: neniun duoblan liberigon, referenckalkulon, posedantan revokon, rajtan
  subaron, mapadon nur kun tenilo, `mapanto`-fiksadon kaj la resursan kalkulon.
- Host-testoj: la novaj strukturoj (`KunhavaMapo` 16 B, `FrambufaInformo` 24 B,
  `ResursaRekordo` 40 B), la numeroj `1`–`25`, `el_bitoj` kaj la erar-kodoj.
- QEMU sur `x86_64` kaj `arm64`: krei/mapi/skribi/legi/revoki kunhavan objekton;
  nurlega mapado en la kompozitoro; frambufa mapado kaj identa piksela haketo;
  `SYS_RESURSOJ` antaŭ kaj post purigo; paneo de la fenestra procezo.
- Miri kaj `cargo-deny` restas en la pordego.

## 11. Malfermitaj decidoj (ne parto de la minimumo)

- Ĉu `SYS_FRAMBUF_AGORDI` venos en ABI 4 aŭ en pli posta aldono.
- Ĉu la kunhava areo estos fiksa aŭ hazardigita (KASLR) en la efektivigo.
- Ĉu H2 bezonas pli ol 64 kunhavajn objektojn aŭ pli ol 128 kapablofendojn;
  la nuna limo estas minimumo por unu eliga surfaco kaj 64 fenestraj surfacoj.
- La preciza formo de la D01/K03 revizio en Lumo; ĝi restas aparta antaŭkondiĉo
  de H2.