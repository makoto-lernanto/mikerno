//! Puraj validigiloj por la ACPI-strukturoj uzataj de M20-B.

const SDT_KAPA_GRANDO: usize = 36;
const RSDP_V1_GRANDO: usize = 20;
const RSDP_V2_GRANDO: usize = 36;
const MAKSAJ_MCFG_REGIONOJ: usize = 16;
const MAKSAJ_DMAR_UNUOJ: usize = 16;
const MAKSAJ_DMAR_SKUOPOJ: usize = 64;
const MAKSAJ_SKUOPAJ_PADOJ: usize = 8;
const MAKSAJ_IVRS_UNUOJ: usize = 16;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Eraro {
    TroMalmulta,
    MisaSubskribo,
    MisaGrando,
    MisaKontrolsumo,
    MisaliniigitaAdreso,
    MisaRezervitaKampo,
    NekongruaStrukturo,
    TroMultajEroj,
    DuoblaSkuopo,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Radiko {
    pub versio: u8,
    pub rsdt: u32,
    pub xsdt: Option<u64>,
}

/// Validigu RSDP-on kaj redonu la adresojn de ĝiaj radikaj tabeloj.
pub fn rsdp(datumoj: &[u8]) -> Result<Radiko, Eraro> {
    if datumoj.len() < RSDP_V1_GRANDO {
        return Err(Eraro::TroMalmulta);
    }
    if &datumoj[..8] != b"RSD PTR " {
        return Err(Eraro::MisaSubskribo);
    }
    if !kontrolsumo(&datumoj[..RSDP_V1_GRANDO]) {
        return Err(Eraro::MisaKontrolsumo);
    }
    let versio = datumoj[15];
    if versio == 1 {
        return Err(Eraro::NekongruaStrukturo);
    }
    let rsdt = u32_le(datumoj, 16)?;
    if versio == 0 {
        return Ok(Radiko {
            versio,
            rsdt,
            xsdt: None,
        });
    }
    if datumoj.len() < RSDP_V2_GRANDO {
        return Err(Eraro::TroMalmulta);
    }
    let longo = u32_le(datumoj, 20)? as usize;
    if !(RSDP_V2_GRANDO..=4096).contains(&longo) || longo > datumoj.len() {
        return Err(Eraro::MisaGrando);
    }
    if !kontrolsumo(&datumoj[..longo]) {
        return Err(Eraro::MisaKontrolsumo);
    }
    Ok(Radiko {
        versio,
        rsdt,
        xsdt: Some(u64_le(datumoj, 24)?),
    })
}

#[derive(Clone, Copy, Debug)]
pub struct Tabelo<'a> {
    pub subskribo: [u8; 4],
    pub datumoj: &'a [u8],
}

/// Kontrolu la komunan ACPI-tabelkapon, longon kaj kontrolsumon.
pub fn tabelo(datumoj: &[u8]) -> Result<Tabelo<'_>, Eraro> {
    if datumoj.len() < SDT_KAPA_GRANDO {
        return Err(Eraro::TroMalmulta);
    }
    let longo = u32_le(datumoj, 4)? as usize;
    if !(SDT_KAPA_GRANDO..=1024 * 1024).contains(&longo) || longo != datumoj.len() {
        return Err(Eraro::MisaGrando);
    }
    if !kontrolsumo(&datumoj[..longo]) {
        return Err(Eraro::MisaKontrolsumo);
    }
    Ok(Tabelo {
        subskribo: datumoj[..4].try_into().expect("kapa longo kontrolita"),
        datumoj,
    })
}

/// Eltiru la tabeladresojn de valida `RSDT` aŭ `XSDT`.
pub fn radikaj_adresoj(datumoj: &[u8], eligo: &mut [u64]) -> Result<usize, Eraro> {
    let tabelo = tabelo(datumoj)?;
    let larĝo = match &tabelo.subskribo {
        b"RSDT" => 4,
        b"XSDT" => 8,
        _ => return Err(Eraro::MisaSubskribo),
    };
    let enhavo = &datumoj[SDT_KAPA_GRANDO..];
    if !enhavo.len().is_multiple_of(larĝo) {
        return Err(Eraro::MisaGrando);
    }
    let nombro = enhavo.len() / larĝo;
    if nombro > eligo.len() {
        return Err(Eraro::TroMultajEroj);
    }
    for (indekso, ero) in enhavo.chunks_exact(larĝo).enumerate() {
        let adreso = if larĝo == 4 {
            u64::from(u32_le(ero, 0)?)
        } else {
            u64_le(ero, 0)?
        };
        if adreso == 0 || eligo[..indekso].contains(&adreso) {
            return Err(Eraro::NekongruaStrukturo);
        }
        eligo[indekso] = adreso;
    }
    Ok(nombro)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct McfgRegiono {
    pub bazo: u64,
    pub segmento: u16,
    pub unua_buso: u8,
    pub lasta_buso: u8,
}

#[derive(Clone, Copy)]
pub struct Mcfg {
    regionoj: [McfgRegiono; MAKSAJ_MCFG_REGIONOJ],
    nombro: usize,
}

impl Mcfg {
    pub fn regionoj(&self) -> &[McfgRegiono] {
        &self.regionoj[..self.nombro]
    }
}

/// Analizu MCFG-regionojn; ĉiu regiono kovras la inkluzivan busintervalon.
pub fn mcfg(datumoj: &[u8]) -> Result<Mcfg, Eraro> {
    let tabelo = tabelo(datumoj)?;
    if tabelo.subskribo != *b"MCFG" {
        return Err(Eraro::MisaSubskribo);
    }
    if datumoj.len() < 44 || !(datumoj.len() - 44).is_multiple_of(16) {
        return Err(Eraro::MisaGrando);
    }
    if datumoj[36..44].iter().any(|b| *b != 0) {
        return Err(Eraro::MisaRezervitaKampo);
    }

    let mut rezulto = Mcfg {
        regionoj: [McfgRegiono {
            bazo: 0,
            segmento: 0,
            unua_buso: 0,
            lasta_buso: 0,
        }; MAKSAJ_MCFG_REGIONOJ],
        nombro: 0,
    };
    for ero in datumoj[44..].as_chunks::<16>().0 {
        if rezulto.nombro == MAKSAJ_MCFG_REGIONOJ {
            return Err(Eraro::TroMultajEroj);
        }
        let bazo = u64_le(ero, 0)?;
        let segmento = u16_le(ero, 8)?;
        let unua_buso = ero[10];
        let lasta_buso = ero[11];
        let nombro_da_busoj = u64::from(lasta_buso)
            .checked_sub(u64::from(unua_buso))
            .and_then(|n| n.checked_add(1))
            .ok_or(Eraro::NekongruaStrukturo)?;
        let regiona_longo = nombro_da_busoj
            .checked_mul(1 << 20)
            .ok_or(Eraro::MisaGrando)?;
        if bazo == 0
            || !bazo.is_multiple_of(1 << 20)
            || unua_buso > lasta_buso
            || bazo.checked_add(regiona_longo).is_none()
        {
            return Err(Eraro::MisaliniigitaAdreso);
        }
        if u32_le(ero, 12)? != 0 {
            return Err(Eraro::MisaRezervitaKampo);
        }
        let nova = McfgRegiono {
            bazo,
            segmento,
            unua_buso,
            lasta_buso,
        };
        if rezulto.regionoj().iter().any(|antaŭa| {
            let antaŭa_longo =
                (u64::from(antaŭa.lasta_buso) - u64::from(antaŭa.unua_buso) + 1) << 20;
            let antaŭa_fino = antaŭa.bazo + antaŭa_longo;
            let sama_segmento = antaŭa.segmento == segmento
                && antaŭa.unua_buso <= lasta_buso
                && unua_buso <= antaŭa.lasta_buso;
            sama_segmento || (antaŭa.bazo < bazo + regiona_longo && bazo < antaŭa_fino)
        }) {
            return Err(Eraro::NekongruaStrukturo);
        }
        rezulto.regionoj[rezulto.nombro] = nova;
        rezulto.nombro += 1;
    }
    Ok(rezulto)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct DmarUnuo {
    pub segmento: u16,
    pub registroj: u64,
    pub grando_de_registroj: u8,
    pub inkluzivas_ĉiujn: bool,
    pub unua_skuopo: usize,
    pub nombro_da_skuopoj: usize,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct DmarSkuopo {
    pub unuo: usize,
    pub tipo: u8,
    pub identigilo: u8,
    pub segmento: u16,
    pub komenca_buso: u8,
    pub pado: [u8; MAKSAJ_SKUOPAJ_PADOJ * 2],
    pub nombro_da_padoj: usize,
}

#[derive(Clone, Copy)]
pub struct Dmar {
    unuoj: [DmarUnuo; MAKSAJ_DMAR_UNUOJ],
    nombro_da_unuoj: usize,
    skuopoj: [DmarSkuopo; MAKSAJ_DMAR_SKUOPOJ],
    nombro_da_skuopoj: usize,
}

impl Dmar {
    pub fn unuoj(&self) -> &[DmarUnuo] {
        &self.unuoj[..self.nombro_da_unuoj]
    }

    pub fn skuopoj(&self) -> &[DmarSkuopo] {
        &self.skuopoj[..self.nombro_da_skuopoj]
    }
}

/// Validigu DRHD-unuojn kaj iliajn PCI-aparatajn skuopojn.
pub fn dmar(datumoj: &[u8]) -> Result<Dmar, Eraro> {
    let tabelo = tabelo(datumoj)?;
    if tabelo.subskribo != *b"DMAR" {
        return Err(Eraro::MisaSubskribo);
    }
    if datumoj.len() < 48 || datumoj[36] > 63 {
        return Err(Eraro::MisaGrando);
    }
    if datumoj[37] & !0x07 != 0 || datumoj[38..48].iter().any(|b| *b != 0) {
        return Err(Eraro::MisaRezervitaKampo);
    }
    let mut rezulto = Dmar {
        unuoj: [DmarUnuo {
            segmento: 0,
            registroj: 0,
            grando_de_registroj: 0,
            inkluzivas_ĉiujn: false,
            unua_skuopo: 0,
            nombro_da_skuopoj: 0,
        }; MAKSAJ_DMAR_UNUOJ],
        nombro_da_unuoj: 0,
        skuopoj: [DmarSkuopo {
            unuo: 0,
            tipo: 0,
            identigilo: 0,
            segmento: 0,
            komenca_buso: 0,
            pado: [0; MAKSAJ_SKUOPAJ_PADOJ * 2],
            nombro_da_padoj: 0,
        }; MAKSAJ_DMAR_SKUOPOJ],
        nombro_da_skuopoj: 0,
    };

    let mut pozicio = 48;
    while pozicio < datumoj.len() {
        if datumoj.len() - pozicio < 4 {
            return Err(Eraro::TroMalmulta);
        }
        let tipo = u16_le(datumoj, pozicio)?;
        let longo = u16_le(datumoj, pozicio + 2)? as usize;
        if longo < 4 || longo > datumoj.len() - pozicio {
            return Err(Eraro::MisaGrando);
        }
        match tipo {
            0 => {
                if longo < 16 {
                    return Err(Eraro::MisaGrando);
                }
                if rezulto.nombro_da_unuoj == MAKSAJ_DMAR_UNUOJ {
                    return Err(Eraro::TroMultajEroj);
                }
                let flagoj = datumoj[pozicio + 4];
                if flagoj & !1 != 0 {
                    return Err(Eraro::MisaRezervitaKampo);
                }
                let segmento = u16_le(datumoj, pozicio + 6)?;
                let registroj = u64_le(datumoj, pozicio + 8)?;
                let grando_de_registroj = datumoj[pozicio + 5];
                let registroa_longo = u64::from(grando_de_registroj.max(1)) * 4096;
                if registroj == 0
                    || !registroj.is_multiple_of(4096)
                    || registroj.checked_add(registroa_longo).is_none()
                {
                    return Err(Eraro::MisaliniigitaAdreso);
                }
                let unuo_indekso = rezulto.nombro_da_unuoj;
                if rezulto
                    .unuoj()
                    .iter()
                    .any(|u| u.segmento == segmento && u.registroj == registroj)
                {
                    return Err(Eraro::NekongruaStrukturo);
                }
                let unua_skuopo = rezulto.nombro_da_skuopoj;
                let mut skuopo_off = pozicio + 16;
                let limo = pozicio + longo;
                while skuopo_off < limo {
                    if limo - skuopo_off < 6 {
                        return Err(Eraro::TroMalmulta);
                    }
                    let skuopa_tipo = datumoj[skuopo_off];
                    let skuopa_longo = datumoj[skuopo_off + 1] as usize;
                    if !(1..=5).contains(&skuopa_tipo)
                        || skuopa_longo < 8
                        || skuopa_longo > limo - skuopo_off
                        || !(skuopa_longo - 6).is_multiple_of(2)
                        || datumoj[skuopo_off + 2] != 0
                        || datumoj[skuopo_off + 3] != 0
                    {
                        return Err(Eraro::MisaGrando);
                    }
                    let padoj = (skuopa_longo - 6) / 2;
                    if padoj > MAKSAJ_SKUOPAJ_PADOJ
                        || rezulto.nombro_da_skuopoj == MAKSAJ_DMAR_SKUOPOJ
                    {
                        return Err(Eraro::TroMultajEroj);
                    }
                    let mut pado = [0; MAKSAJ_SKUOPAJ_PADOJ * 2];
                    for i in 0..padoj {
                        let aparato = datumoj[skuopo_off + 6 + i * 2];
                        let funkcio = datumoj[skuopo_off + 7 + i * 2];
                        if aparato > 31 || funkcio > 7 {
                            return Err(Eraro::NekongruaStrukturo);
                        }
                        pado[i * 2] = aparato;
                        pado[i * 2 + 1] = funkcio;
                    }
                    let nova = DmarSkuopo {
                        unuo: unuo_indekso,
                        tipo: skuopa_tipo,
                        identigilo: datumoj[skuopo_off + 4],
                        segmento,
                        komenca_buso: datumoj[skuopo_off + 5],
                        pado,
                        nombro_da_padoj: padoj,
                    };
                    if rezulto.skuopoj().iter().any(|s| {
                        s.tipo == nova.tipo
                            && s.identigilo == nova.identigilo
                            && s.segmento == nova.segmento
                            && s.komenca_buso == nova.komenca_buso
                            && s.pado[..s.nombro_da_padoj * 2]
                                == nova.pado[..nova.nombro_da_padoj * 2]
                    }) {
                        return Err(Eraro::DuoblaSkuopo);
                    }
                    rezulto.skuopoj[rezulto.nombro_da_skuopoj] = nova;
                    rezulto.nombro_da_skuopoj += 1;
                    skuopo_off += skuopa_longo;
                }
                rezulto.unuoj[unuo_indekso] = DmarUnuo {
                    segmento,
                    registroj,
                    grando_de_registroj,
                    inkluzivas_ĉiujn: flagoj & 1 != 0,
                    unua_skuopo,
                    nombro_da_skuopoj: rezulto.nombro_da_skuopoj - unua_skuopo,
                };
                rezulto.nombro_da_unuoj += 1;
            }
            1 => {
                if longo < 24 || datumoj[pozicio + 4..pozicio + 6].iter().any(|b| *b != 0) {
                    return Err(Eraro::MisaGrando);
                }
                let bazo = u64_le(datumoj, pozicio + 8)?;
                let fino = u64_le(datumoj, pozicio + 16)?;
                if bazo == 0
                    || !bazo.is_multiple_of(4096)
                    || fino < bazo
                    || fino
                        .checked_add(1)
                        .is_none_or(|fino| !fino.is_multiple_of(4096))
                {
                    return Err(Eraro::MisaliniigitaAdreso);
                }
                validigi_skuopojn(datumoj, pozicio + 24, pozicio + longo)?;
            }
            2 => {
                if longo < 8 || datumoj[pozicio + 4] & !1 != 0 || datumoj[pozicio + 5] != 0 {
                    return Err(Eraro::MisaRezervitaKampo);
                }
                validigi_skuopojn(datumoj, pozicio + 8, pozicio + longo)?;
            }
            3 => {
                if longo < 20 || datumoj[pozicio + 4..pozicio + 8].iter().any(|b| *b != 0) {
                    return Err(Eraro::MisaGrando);
                }
                let bazo = u64_le(datumoj, pozicio + 8)?;
                if bazo == 0 || !bazo.is_multiple_of(4096) {
                    return Err(Eraro::MisaliniigitaAdreso);
                }
            }
            4 if longo < 10
                || datumoj[pozicio + 4..pozicio + 7].iter().any(|b| *b != 0)
                || datumoj[pozicio + longo - 1] != 0
                || datumoj[pozicio + 8] == 0 =>
            {
                return Err(Eraro::MisaGrando);
            }
            4 => {}
            _ => {}
        }
        pozicio += longo;
    }
    Ok(rezulto)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct IvrsUnuo {
    pub segmento: u16,
    pub registroj: u64,
    pub aparato: u16,
    pub kapabla_deŝovo: u16,
    pub tipo: u8,
    pub unua_eniro: usize,
    pub nombro_da_eniroj: usize,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct IvrsEniro {
    pub unuo: usize,
    pub tipo: u8,
    pub aparato: u16,
    pub datumaro: u8,
    pub longo: u8,
}

#[derive(Clone, Copy)]
pub struct Ivrs {
    unuoj: [IvrsUnuo; MAKSAJ_IVRS_UNUOJ],
    nombro: usize,
    eniroj: [IvrsEniro; 128],
    nombro_da_eniroj: usize,
}

impl Ivrs {
    pub fn unuoj(&self) -> &[IvrsUnuo] {
        &self.unuoj[..self.nombro]
    }

    pub fn eniroj(&self) -> &[IvrsEniro] {
        &self.eniroj[..self.nombro_da_eniroj]
    }
}

/// Validigu IVRS-kapojn kaj la limojn de ĉiu IVHD-aparata eniro.
pub fn ivrs(datumoj: &[u8]) -> Result<Ivrs, Eraro> {
    let tabelo = tabelo(datumoj)?;
    if tabelo.subskribo != *b"IVRS" {
        return Err(Eraro::MisaSubskribo);
    }
    if datumoj.len() < 48 {
        return Err(Eraro::TroMalmulta);
    }
    if datumoj[40..48].iter().any(|b| *b != 0) {
        return Err(Eraro::MisaRezervitaKampo);
    }
    let mut rezulto = Ivrs {
        unuoj: [IvrsUnuo {
            segmento: 0,
            registroj: 0,
            aparato: 0,
            kapabla_deŝovo: 0,
            tipo: 0,
            unua_eniro: 0,
            nombro_da_eniroj: 0,
        }; MAKSAJ_IVRS_UNUOJ],
        nombro: 0,
        eniroj: [IvrsEniro {
            unuo: 0,
            tipo: 0,
            aparato: 0,
            datumaro: 0,
            longo: 0,
        }; 128],
        nombro_da_eniroj: 0,
    };
    let mut pozicio = 48;
    while pozicio < datumoj.len() {
        if datumoj.len() - pozicio < 4 {
            return Err(Eraro::TroMalmulta);
        }
        let tipo = datumoj[pozicio];
        let longo = u16_le(datumoj, pozicio + 2)? as usize;
        if longo < 4 || longo > datumoj.len() - pozicio {
            return Err(Eraro::MisaGrando);
        }
        match tipo {
            0x10 | 0x11 => {
                let kapa_longo = if tipo == 0x10 { 24 } else { 38 };
                if longo < kapa_longo || rezulto.nombro == MAKSAJ_IVRS_UNUOJ {
                    return Err(Eraro::MisaGrando);
                }
                let aparato = u16_le(datumoj, pozicio + 4)?;
                let kapabla_deŝovo = u16_le(datumoj, pozicio + 6)?;
                let registroj = u64_le(datumoj, pozicio + 8)?;
                let segmento = u16_le(datumoj, pozicio + 16)?;
                if datumoj[pozicio + 1] & !0x1f != 0 {
                    return Err(Eraro::MisaRezervitaKampo);
                }
                if registroj == 0
                    || !registroj.is_multiple_of(4096)
                    || registroj.checked_add(4096).is_none()
                {
                    return Err(Eraro::MisaliniigitaAdreso);
                }
                if tipo == 0x11 && datumoj[pozicio + 30..pozicio + 38].iter().any(|b| *b != 0) {
                    return Err(Eraro::MisaRezervitaKampo);
                }
                let unuo_indekso = rezulto.nombro;
                let unua_eniro = rezulto.nombro_da_eniroj;
                let mut ero = pozicio + kapa_longo;
                let fino = pozicio + longo;
                while ero < fino {
                    let enira_tipo = datumoj[ero];
                    let enira_longo = match enira_tipo & 0xc0 {
                        0x00 if enira_tipo <= 4 => 4,
                        0x40 if matches!(
                            enira_tipo,
                            0x40 | 0x41 | 0x42 | 0x43 | 0x46 | 0x47 | 0x48
                        ) =>
                        {
                            8
                        }
                        0xc0 if enira_tipo == 0xf0 => {
                            if fino - ero < 22 {
                                return Err(Eraro::TroMalmulta);
                            }
                            if datumoj[ero + 20] > 2 {
                                return Err(Eraro::NekongruaStrukturo);
                            }
                            let longo = 22usize
                                .checked_add(datumoj[ero + 21] as usize)
                                .ok_or(Eraro::MisaGrando)?;
                            if longo > fino - ero {
                                return Err(Eraro::MisaGrando);
                            }
                            longo
                        }
                        _ => return Err(Eraro::NekongruaStrukturo),
                    };
                    if enira_longo > fino - ero {
                        return Err(Eraro::MisaGrando);
                    }
                    if enira_tipo & 0xc0 != 0xc0 {
                        if rezulto.nombro_da_eniroj == rezulto.eniroj.len() {
                            return Err(Eraro::TroMultajEroj);
                        }
                        let aparato = u16::from_le_bytes([datumoj[ero + 1], datumoj[ero + 2]]);
                        if matches!(enira_tipo & 0x3f, 0x02 | 0x03)
                            && rezulto.eniroj[unua_eniro..rezulto.nombro_da_eniroj]
                                .iter()
                                .any(|antaŭa| {
                                    antaŭa.aparato == aparato && antaŭa.tipo == enira_tipo
                                })
                        {
                            return Err(Eraro::DuoblaSkuopo);
                        }
                        rezulto.eniroj[rezulto.nombro_da_eniroj] = IvrsEniro {
                            unuo: unuo_indekso,
                            tipo: enira_tipo,
                            aparato,
                            datumaro: datumoj[ero + 3],
                            longo: enira_longo as u8,
                        };
                        rezulto.nombro_da_eniroj += 1;
                    }
                    ero += enira_longo;
                }
                if rezulto
                    .unuoj()
                    .iter()
                    .any(|u| u.segmento == segmento && u.registroj == registroj)
                {
                    return Err(Eraro::NekongruaStrukturo);
                }
                rezulto.unuoj[rezulto.nombro] = IvrsUnuo {
                    segmento,
                    registroj,
                    aparato,
                    kapabla_deŝovo,
                    tipo,
                    unua_eniro,
                    nombro_da_eniroj: rezulto.nombro_da_eniroj - unua_eniro,
                };
                rezulto.nombro += 1;
            }
            0x40 => return Err(Eraro::NekongruaStrukturo),
            0x20..=0x22 => {
                if longo < 32
                    || datumoj[pozicio + 1] & !0x0f != 0
                    || datumoj[pozicio + 8..pozicio + 16].iter().any(|b| *b != 0)
                {
                    return Err(Eraro::MisaGrando);
                }
                let bazo = u64_le(datumoj, pozicio + 16)?;
                let amplekso = u64_le(datumoj, pozicio + 24)?;
                if bazo == 0 || amplekso == 0 || bazo.checked_add(amplekso).is_none() {
                    return Err(Eraro::NekongruaStrukturo);
                }
            }
            _ => {}
        }
        pozicio += longo;
    }
    Ok(rezulto)
}

fn validigi_skuopojn(datumoj: &[u8], mut pozicio: usize, fino: usize) -> Result<(), Eraro> {
    while pozicio < fino {
        if fino - pozicio < 6 {
            return Err(Eraro::TroMalmulta);
        }
        let tipo = datumoj[pozicio];
        let longo = datumoj[pozicio + 1] as usize;
        if !(1..=5).contains(&tipo)
            || longo < 8
            || longo > fino - pozicio
            || !(longo - 6).is_multiple_of(2)
            || datumoj[pozicio + 2] != 0
            || datumoj[pozicio + 3] != 0
        {
            return Err(Eraro::MisaGrando);
        }
        for pado in datumoj[pozicio + 6..pozicio + longo].as_chunks::<2>().0 {
            if pado[0] > 31 || pado[1] > 7 {
                return Err(Eraro::NekongruaStrukturo);
            }
        }
        pozicio += longo;
    }
    Ok(())
}

fn kontrolsumo(datumoj: &[u8]) -> bool {
    datumoj
        .iter()
        .fold(0u8, |sumo, bajto| sumo.wrapping_add(*bajto))
        == 0
}

fn u16_le(datumoj: &[u8], pozicio: usize) -> Result<u16, Eraro> {
    let bajtoj = datumoj
        .get(pozicio..pozicio.checked_add(2).ok_or(Eraro::MisaGrando)?)
        .ok_or(Eraro::TroMalmulta)?;
    Ok(u16::from_le_bytes([bajtoj[0], bajtoj[1]]))
}

fn u32_le(datumoj: &[u8], pozicio: usize) -> Result<u32, Eraro> {
    let bajtoj = datumoj
        .get(pozicio..pozicio.checked_add(4).ok_or(Eraro::MisaGrando)?)
        .ok_or(Eraro::TroMalmulta)?;
    Ok(u32::from_le_bytes(
        bajtoj.try_into().expect("longo kontrolita"),
    ))
}

fn u64_le(datumoj: &[u8], pozicio: usize) -> Result<u64, Eraro> {
    let bajtoj = datumoj
        .get(pozicio..pozicio.checked_add(8).ok_or(Eraro::MisaGrando)?)
        .ok_or(Eraro::TroMalmulta)?;
    Ok(u64::from_le_bytes(
        bajtoj.try_into().expect("longo kontrolita"),
    ))
}

#[cfg(test)]
mod testoj {
    use super::*;

    fn pretigi_tabelon(subskribo: &[u8; 4], longo: usize) -> Vec<u8> {
        let mut datumoj = vec![0; longo];
        datumoj[..4].copy_from_slice(subskribo);
        datumoj[4..8].copy_from_slice(&(longo as u32).to_le_bytes());
        datumoj[8] = 1;
        datumoj
    }

    fn fini_kontrolsumon(datumoj: &mut [u8], pozicio: usize) {
        datumoj[pozicio] = 0;
        let sumo = datumoj.iter().fold(0u8, |sumo, b| sumo.wrapping_add(*b));
        datumoj[pozicio] = 0u8.wrapping_sub(sumo);
    }

    #[test]
    fn mcfg_validigas_regionojn_kaj_rifuzas_kovritajn_busojn() {
        let mut datumoj = pretigi_tabelon(b"MCFG", 60);
        datumoj[44..52].copy_from_slice(&0x8000_0000u64.to_le_bytes());
        datumoj[52..54].copy_from_slice(&2u16.to_le_bytes());
        datumoj[54] = 0;
        datumoj[55] = 15;
        fini_kontrolsumon(&mut datumoj, 9);
        let regionoj = mcfg(&datumoj).unwrap();
        assert_eq!(
            regionoj.regionoj(),
            &[McfgRegiono {
                bazo: 0x8000_0000,
                segmento: 2,
                unua_buso: 0,
                lasta_buso: 15
            }]
        );

        let mut duobla = pretigi_tabelon(b"MCFG", 76);
        duobla[44..52].copy_from_slice(&0x8000_0000u64.to_le_bytes());
        duobla[52..54].copy_from_slice(&2u16.to_le_bytes());
        duobla[55] = 15;
        duobla[60..68].copy_from_slice(&0x8010_0000u64.to_le_bytes());
        duobla[68..70].copy_from_slice(&2u16.to_le_bytes());
        duobla[70] = 8;
        duobla[71] = 20;
        fini_kontrolsumon(&mut duobla, 9);
        assert!(matches!(mcfg(&duobla), Err(Eraro::NekongruaStrukturo)));

        let mut interkovrita_memoro = pretigi_tabelon(b"MCFG", 76);
        interkovrita_memoro[44..52].copy_from_slice(&0x8000_0000u64.to_le_bytes());
        interkovrita_memoro[54] = 0;
        interkovrita_memoro[55] = 15;
        interkovrita_memoro[60..68].copy_from_slice(&0x8080_0000u64.to_le_bytes());
        interkovrita_memoro[68..70].copy_from_slice(&1u16.to_le_bytes());
        interkovrita_memoro[71] = 15;
        fini_kontrolsumon(&mut interkovrita_memoro, 9);
        assert!(matches!(
            mcfg(&interkovrita_memoro),
            Err(Eraro::NekongruaStrukturo)
        ));

        let mut tro_multaj = pretigi_tabelon(b"MCFG", 44 + 17 * 16);
        for (indekso, ero) in tro_multaj[44..].chunks_exact_mut(16).enumerate() {
            ero[..8]
                .copy_from_slice(&(0x9000_0000u64 + (indekso as u64) * (1 << 20)).to_le_bytes());
            ero[8..10].copy_from_slice(&(indekso as u16).to_le_bytes());
            ero[11] = 0;
        }
        fini_kontrolsumon(&mut tro_multaj, 9);
        assert!(matches!(mcfg(&tro_multaj), Err(Eraro::TroMultajEroj)));
    }

    #[test]
    fn tabelo_kontrolas_kapon_longon_kaj_kontrolsumon() {
        let mut datumoj = pretigi_tabelon(b"TEST", SDT_KAPA_GRANDO);
        fini_kontrolsumon(&mut datumoj, 9);
        assert!(tabelo(&datumoj).is_ok());
        assert_eq!(
            tabelo(&datumoj[..SDT_KAPA_GRANDO - 1]).unwrap_err(),
            Eraro::TroMalmulta
        );
        datumoj[35] ^= 1;
        assert_eq!(tabelo(&datumoj).unwrap_err(), Eraro::MisaKontrolsumo);
    }

    #[test]
    fn dmar_rifuzas_tranĉitan_eraron_kaj_nesubtenatan_ivhd() {
        let mut tranĉita = pretigi_tabelon(b"DMAR", 52);
        tranĉita[48..50].copy_from_slice(&0u16.to_le_bytes());
        tranĉita[50..52].copy_from_slice(&8u16.to_le_bytes());
        fini_kontrolsumon(&mut tranĉita, 9);
        assert!(matches!(dmar(&tranĉita), Err(Eraro::MisaGrando)));

        let mut ivhd_40 = pretigi_tabelon(b"IVRS", 52);
        ivhd_40[48] = 0x40;
        ivhd_40[50..52].copy_from_slice(&4u16.to_le_bytes());
        fini_kontrolsumon(&mut ivhd_40, 9);
        assert!(matches!(ivrs(&ivhd_40), Err(Eraro::NekongruaStrukturo)));
    }

    #[test]
    fn xsdt_elprenas_adresojn_kaj_rifuzas_duoblaĵojn() {
        let mut datumoj = pretigi_tabelon(b"XSDT", 52);
        datumoj[36..44].copy_from_slice(&0x1003u64.to_le_bytes());
        datumoj[44..52].copy_from_slice(&0x2007u64.to_le_bytes());
        fini_kontrolsumon(&mut datumoj, 9);
        let mut adresoj = [0; 2];
        assert_eq!(radikaj_adresoj(&datumoj, &mut adresoj), Ok(2));
        assert_eq!(adresoj, [0x1003, 0x2007]);

        datumoj[44..52].copy_from_slice(&0x1003u64.to_le_bytes());
        fini_kontrolsumon(&mut datumoj, 9);
        assert_eq!(
            radikaj_adresoj(&datumoj, &mut adresoj),
            Err(Eraro::NekongruaStrukturo)
        );
    }

    #[test]
    fn dmar_validigas_unuon_kaj_skuopon() {
        let mut datumoj = pretigi_tabelon(b"DMAR", 72);
        datumoj[36] = 39;
        datumoj[48..50].copy_from_slice(&0u16.to_le_bytes());
        datumoj[50..52].copy_from_slice(&24u16.to_le_bytes());
        datumoj[52] = 1;
        datumoj[54..56].copy_from_slice(&3u16.to_le_bytes());
        datumoj[56..64].copy_from_slice(&0xfed9_0000u64.to_le_bytes());
        datumoj[64] = 1;
        datumoj[65] = 8;
        datumoj[69] = 2;
        datumoj[70] = 0;
        fini_kontrolsumon(&mut datumoj, 9);

        let analizo = dmar(&datumoj).unwrap();
        assert_eq!(analizo.unuoj().len(), 1);
        assert_eq!(analizo.unuoj()[0].segmento, 3);
        assert_eq!(analizo.skuopoj()[0].komenca_buso, 2);

        datumoj[65] = 7;
        fini_kontrolsumon(&mut datumoj, 9);
        assert!(dmar(&datumoj).is_err());
    }

    #[test]
    fn ivrs_kontrolas_la_limojn_de_ivhd_eniroj() {
        let mut datumoj = pretigi_tabelon(b"IVRS", 72);
        datumoj[48] = 0x10;
        datumoj[50..52].copy_from_slice(&24u16.to_le_bytes());
        datumoj[52..54].copy_from_slice(&0x100u16.to_le_bytes());
        datumoj[56..64].copy_from_slice(&0xfed8_0000u64.to_le_bytes());
        fini_kontrolsumon(&mut datumoj, 9);
        assert_eq!(ivrs(&datumoj).unwrap().unuoj()[0].registroj, 0xfed8_0000);

        datumoj[50..52].copy_from_slice(&23u16.to_le_bytes());
        fini_kontrolsumon(&mut datumoj, 9);
        assert!(matches!(ivrs(&datumoj), Err(Eraro::MisaGrando)));

        let mut malbona_eniro = pretigi_tabelon(b"IVRS", 76);
        malbona_eniro[48] = 0x10;
        malbona_eniro[50..52].copy_from_slice(&28u16.to_le_bytes());
        malbona_eniro[56..64].copy_from_slice(&0xfed8_0000u64.to_le_bytes());
        malbona_eniro[72] = 0xc0;
        fini_kontrolsumon(&mut malbona_eniro, 9);
        assert!(matches!(
            ivrs(&malbona_eniro),
            Err(Eraro::NekongruaStrukturo)
        ));

        let mut ivhd_11 = pretigi_tabelon(b"IVRS", 86);
        ivhd_11[48] = 0x11;
        ivhd_11[50..52].copy_from_slice(&38u16.to_le_bytes());
        ivhd_11[56..64].copy_from_slice(&0xfed8_0000u64.to_le_bytes());
        fini_kontrolsumon(&mut ivhd_11, 9);
        assert_eq!(ivrs(&ivhd_11).unwrap().unuoj()[0].tipo, 0x11);

        ivhd_11[50..52].copy_from_slice(&40u16.to_le_bytes());
        fini_kontrolsumon(&mut ivhd_11, 9);
        assert!(matches!(ivrs(&ivhd_11), Err(Eraro::MisaGrando)));
    }

    #[test]
    fn rsdp_postulas_ambaŭ_kontrolsumojn_en_revizie_du() {
        let mut datumoj = [0; RSDP_V2_GRANDO];
        datumoj[..8].copy_from_slice(b"RSD PTR ");
        datumoj[15] = 2;
        datumoj[20..24].copy_from_slice(&(RSDP_V2_GRANDO as u32).to_le_bytes());
        datumoj[24..32].copy_from_slice(&0x1234_0000u64.to_le_bytes());
        datumoj[8] = 0;
        let sumo = datumoj[..RSDP_V1_GRANDO]
            .iter()
            .fold(0u8, |sumo, b| sumo.wrapping_add(*b));
        datumoj[8] = 0u8.wrapping_sub(sumo);
        fini_kontrolsumon(&mut datumoj, 32);
        assert_eq!(rsdp(&datumoj).unwrap().xsdt, Some(0x1234_0000));
        datumoj[35] ^= 1;
        assert_eq!(rsdp(&datumoj), Err(Eraro::MisaKontrolsumo));
    }
}
