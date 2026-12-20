//! Puraj analiziloj por PCIe- kaj SMMUv3-informoj en FDT.

const MAGIO: u32 = 0xd00d_feed;
const MAKSA_FDT_GRANDO: usize = 16 * 1024 * 1024;
const MAKSAJ_NODOJ: usize = 128;
const MAKSAJ_ECAMOJ: usize = 8;
const MAKSAJ_SMMUOJ: usize = 8;
const MAKSAJ_MAPOJ: usize = 32;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Eraro {
    MisaKaplinio,
    MisaGrando,
    MisaTokeno,
    TroMultajNodoj,
    TroMultajAparatoj,
    MisaReg,
    MisaInterrompo,
    MisaIommuĈelo,
    MisaIommuMapo,
    DuoblaPhandle,
    NekonataSmmu,
    KovritaRequesterId,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Ecam {
    pub bazo: u64,
    pub longo: u64,
    pub segmento: u16,
    pub unua_buso: u8,
    pub lasta_buso: u8,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Smmu {
    pub phandle: u32,
    pub bazo: u64,
    pub longo: u64,
    pub iommu_ĉeloj: u32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct IommuMapo {
    pub requester_id: u32,
    pub stream_id: u32,
    pub nombro: u32,
    pub phandle: u32,
}

#[derive(Clone, Copy)]
pub struct Analizo {
    ecamoj: [Ecam; MAKSAJ_ECAMOJ],
    nombro_da_ecamoj: usize,
    smmuoj: [Smmu; MAKSAJ_SMMUOJ],
    nombro_da_smmuoj: usize,
    mapoj: [IommuMapo; MAKSAJ_MAPOJ],
    nombro_da_mapoj: usize,
}

impl Analizo {
    pub fn ecamoj(&self) -> &[Ecam] {
        &self.ecamoj[..self.nombro_da_ecamoj]
    }

    pub fn smmuoj(&self) -> &[Smmu] {
        &self.smmuoj[..self.nombro_da_smmuoj]
    }

    pub fn mapoj(&self) -> &[IommuMapo] {
        &self.mapoj[..self.nombro_da_mapoj]
    }
}

#[derive(Clone, Copy)]
struct Nodo {
    gepatraj_adresaj_ĉeloj: u32,
    gepatraj_grandaj_ĉeloj: u32,
    propraĵa_adresaj_ĉeloj: u32,
    propraĵa_grandaj_ĉeloj: u32,
    adresaj_ĉeloj_agorditaj: bool,
    grandaj_ĉeloj_agorditaj: bool,
    kongruaj: Option<(usize, usize)>,
    reg: Option<(usize, usize)>,
    busa_intervalo: Option<(usize, usize)>,
    iommu_mapo: Option<(usize, usize)>,
    iommu_map_masko: Option<u32>,
    pci_domajno: Option<u32>,
    phandle: Option<u32>,
    iommu_ĉeloj: Option<u32>,
    interrompoj: bool,
}

impl Nodo {
    const MALPLENA: Self = Self {
        gepatraj_adresaj_ĉeloj: 2,
        gepatraj_grandaj_ĉeloj: 1,
        propraĵa_adresaj_ĉeloj: 2,
        propraĵa_grandaj_ĉeloj: 1,
        adresaj_ĉeloj_agorditaj: false,
        grandaj_ĉeloj_agorditaj: false,
        kongruaj: None,
        reg: None,
        busa_intervalo: None,
        iommu_mapo: None,
        iommu_map_masko: None,
        pci_domajno: None,
        phandle: None,
        iommu_ĉeloj: None,
        interrompoj: false,
    };
}

/// Analizu la FDT-nodon de PCIe ECAM kaj ĝiajn SMMUv3-mapojn.
///
/// La funkcio estas pure bajta: ĝi ne aliras MMIO-on kaj sekve taŭgas por
/// gastigaj provoj de malbonformaj firmvaraj datumoj.
pub fn analizi(datumoj: &[u8]) -> Result<Analizo, Eraro> {
    if datumoj.len() < 40 || be32(datumoj, 0)? != MAGIO {
        return Err(Eraro::MisaKaplinio);
    }
    let tuta = be32(datumoj, 4)? as usize;
    let struktura_off = be32(datumoj, 8)? as usize;
    let ĉeno_off = be32(datumoj, 12)? as usize;
    let ĉeno_grando = be32(datumoj, 32)? as usize;
    let struktura_grando = be32(datumoj, 36)? as usize;
    if !(40..=MAKSA_FDT_GRANDO).contains(&tuta) || tuta > datumoj.len() {
        return Err(Eraro::MisaGrando);
    }
    let struktura_fino = struktura_off
        .checked_add(struktura_grando)
        .ok_or(Eraro::MisaGrando)?;
    let ĉeno_fino = ĉeno_off.checked_add(ĉeno_grando).ok_or(Eraro::MisaGrando)?;
    if struktura_off < 40
        || ĉeno_off < 40
        || struktura_fino > tuta
        || ĉeno_fino > tuta
        || !struktura_off.is_multiple_of(4)
    {
        return Err(Eraro::MisaGrando);
    }

    let mut nodoj = [Nodo::MALPLENA; MAKSAJ_NODOJ];
    let mut nombro_da_nodoj = 0usize;
    let mut stako = [0usize; MAKSAJ_NODOJ];
    let mut profundo = 0usize;
    let mut pozicio = struktura_off;
    let mut finiĝis = false;
    while pozicio + 4 <= struktura_fino {
        let tokeno = be32(datumoj, pozicio)?;
        pozicio += 4;
        match tokeno {
            1 => {
                let fino = datumoj[pozicio..struktura_fino]
                    .iter()
                    .position(|b| *b == 0)
                    .map(|n| pozicio + n)
                    .ok_or(Eraro::MisaTokeno)?;
                let sekva = (fino + 1).next_multiple_of(4);
                if sekva > struktura_fino || nombro_da_nodoj == MAKSAJ_NODOJ {
                    return Err(Eraro::TroMultajNodoj);
                }
                let gepatro = (profundo != 0).then(|| stako[profundo - 1]);
                let nova = if let Some(parent) = gepatro {
                    Nodo {
                        gepatraj_adresaj_ĉeloj: nodoj[parent].propraĵa_adresaj_ĉeloj,
                        gepatraj_grandaj_ĉeloj: nodoj[parent].propraĵa_grandaj_ĉeloj,
                        ..Nodo::MALPLENA
                    }
                } else {
                    Nodo::MALPLENA
                };
                nodoj[nombro_da_nodoj] = nova;
                stako[profundo] = nombro_da_nodoj;
                nombro_da_nodoj += 1;
                profundo += 1;
                pozicio = sekva;
            }
            2 => {
                if profundo == 0 {
                    return Err(Eraro::MisaTokeno);
                }
                profundo -= 1;
            }
            3 => {
                if profundo == 0 || pozicio + 8 > struktura_fino {
                    return Err(Eraro::MisaTokeno);
                }
                let longo = be32(datumoj, pozicio)? as usize;
                let nomo_off = be32(datumoj, pozicio + 4)? as usize;
                pozicio += 8;
                let valoro_off = pozicio;
                let valoro_fino = pozicio.checked_add(longo).ok_or(Eraro::MisaGrando)?;
                if valoro_fino > struktura_fino || nomo_off >= ĉeno_grando {
                    return Err(Eraro::MisaGrando);
                }
                pozicio = valoro_fino.next_multiple_of(4);
                if pozicio > struktura_fino {
                    return Err(Eraro::MisaGrando);
                }
                let nomo_komenco = ĉeno_off + nomo_off;
                let nomo_fino = datumoj[nomo_komenco..ĉeno_fino]
                    .iter()
                    .position(|b| *b == 0)
                    .map(|n| nomo_komenco + n)
                    .ok_or(Eraro::MisaTokeno)?;
                let nomo = &datumoj[nomo_komenco..nomo_fino];
                let nodo = &mut nodoj[stako[profundo - 1]];
                match nomo {
                    b"compatible" => {
                        if nodo.kongruaj.replace((valoro_off, longo)).is_some() {
                            return Err(Eraro::MisaTokeno);
                        }
                    }
                    b"reg" => {
                        if nodo.reg.replace((valoro_off, longo)).is_some() {
                            return Err(Eraro::MisaReg);
                        }
                    }
                    b"bus-range" => {
                        if nodo.busa_intervalo.replace((valoro_off, longo)).is_some() {
                            return Err(Eraro::MisaReg);
                        }
                    }
                    b"iommu-map" => {
                        if nodo.iommu_mapo.replace((valoro_off, longo)).is_some() {
                            return Err(Eraro::MisaIommuMapo);
                        }
                    }
                    b"iommu-map-mask" => {
                        if longo != 4 || nodo.iommu_map_masko.is_some() {
                            return Err(Eraro::MisaIommuMapo);
                        }
                        nodo.iommu_map_masko = Some(be32(datumoj, valoro_off)?);
                    }
                    b"linux,pci-domain" => {
                        if longo != 4 || nodo.pci_domajno.is_some() {
                            return Err(Eraro::MisaReg);
                        }
                        nodo.pci_domajno = Some(be32(datumoj, valoro_off)?);
                    }
                    b"phandle" | b"linux,phandle" => {
                        if longo != 4 {
                            return Err(Eraro::DuoblaPhandle);
                        }
                        let phandle = be32(datumoj, valoro_off)?;
                        if phandle == 0 || nodo.phandle.is_some_and(|p| p != phandle) {
                            return Err(Eraro::DuoblaPhandle);
                        }
                        nodo.phandle = Some(phandle);
                    }
                    b"#address-cells" => {
                        if longo != 4 || nodo.adresaj_ĉeloj_agorditaj {
                            return Err(Eraro::MisaReg);
                        }
                        nodo.propraĵa_adresaj_ĉeloj = be32(datumoj, valoro_off)?;
                        nodo.adresaj_ĉeloj_agorditaj = true;
                    }
                    b"#size-cells" => {
                        if longo != 4 || nodo.grandaj_ĉeloj_agorditaj {
                            return Err(Eraro::MisaReg);
                        }
                        nodo.propraĵa_grandaj_ĉeloj = be32(datumoj, valoro_off)?;
                        nodo.grandaj_ĉeloj_agorditaj = true;
                    }
                    b"#iommu-cells" => {
                        if longo != 4 || nodo.iommu_ĉeloj.is_some() {
                            return Err(Eraro::MisaIommuĈelo);
                        }
                        nodo.iommu_ĉeloj = Some(be32(datumoj, valoro_off)?);
                    }
                    b"interrupts" | b"interrupts-extended" => {
                        nodo.interrompoj = longo > 0 && longo.is_multiple_of(4);
                    }
                    _ => {}
                }
            }
            4 => {}
            9 => {
                finiĝis = true;
                break;
            }
            _ => return Err(Eraro::MisaTokeno),
        }
    }
    if !finiĝis || profundo != 0 {
        return Err(Eraro::MisaTokeno);
    }

    let mut rezulto = Analizo {
        ecamoj: [Ecam {
            bazo: 0,
            longo: 0,
            segmento: 0,
            unua_buso: 0,
            lasta_buso: 0,
        }; MAKSAJ_ECAMOJ],
        nombro_da_ecamoj: 0,
        smmuoj: [Smmu {
            phandle: 0,
            bazo: 0,
            longo: 0,
            iommu_ĉeloj: 0,
        }; MAKSAJ_SMMUOJ],
        nombro_da_smmuoj: 0,
        mapoj: [IommuMapo {
            requester_id: 0,
            stream_id: 0,
            nombro: 0,
            phandle: 0,
        }; MAKSAJ_MAPOJ],
        nombro_da_mapoj: 0,
    };

    for nodo in &nodoj[..nombro_da_nodoj] {
        let Some((komenco, longo)) = nodo.kongruaj else {
            continue;
        };
        let kongruaj = &datumoj[komenco..komenco + longo];
        if enhavas(kongruaj, b"pci-host-ecam-generic") {
            if rezulto.nombro_da_ecamoj == MAKSAJ_ECAMOJ {
                return Err(Eraro::TroMultajAparatoj);
            }
            let (bazo, grando) = reg(datumoj, nodo)?;
            let (bus_off, bus_len) = nodo.busa_intervalo.ok_or(Eraro::MisaReg)?;
            if bus_len != 8 {
                return Err(Eraro::MisaReg);
            }
            let unua = be32(datumoj, bus_off)?;
            let lasta = be32(datumoj, bus_off + 4)?;
            let Some(fino) = bazo.checked_add(grando) else {
                return Err(Eraro::MisaReg);
            };
            if bazo == 0
                || !bazo.is_multiple_of(1 << 20)
                || unua > lasta
                || lasta > 255
                || fino > 1 << 40
            {
                return Err(Eraro::MisaReg);
            }
            let atendata = (lasta as u64 - unua as u64 + 1) << 20;
            if grando != atendata {
                return Err(Eraro::MisaReg);
            }
            let segmento =
                u16::try_from(nodo.pci_domajno.unwrap_or(0)).map_err(|_| Eraro::MisaReg)?;
            if rezulto.ecamoj().iter().any(|antaŭa| {
                (antaŭa.segmento == segmento
                    && antaŭa.unua_buso <= lasta as u8
                    && unua as u8 <= antaŭa.lasta_buso)
                    || (antaŭa.bazo < fino && bazo < antaŭa.bazo + antaŭa.longo)
            }) {
                return Err(Eraro::MisaReg);
            }
            rezulto.ecamoj[rezulto.nombro_da_ecamoj] = Ecam {
                bazo,
                longo: grando,
                segmento,
                unua_buso: unua as u8,
                lasta_buso: lasta as u8,
            };
            rezulto.nombro_da_ecamoj += 1;
            if let Some((map_off, map_len)) = nodo.iommu_mapo {
                if map_len == 0 || !map_len.is_multiple_of(16) {
                    return Err(Eraro::MisaIommuMapo);
                }
                for ero in datumoj[map_off..map_off + map_len].as_chunks::<16>().0 {
                    if rezulto.nombro_da_mapoj == MAKSAJ_MAPOJ {
                        return Err(Eraro::TroMultajAparatoj);
                    }
                    let requester_id = be32(ero, 0)? & nodo.iommu_map_masko.unwrap_or(u32::MAX);
                    let phandle = be32(ero, 4)?;
                    let stream_id = be32(ero, 8)?;
                    let nombro = be32(ero, 12)?;
                    let fino = requester_id
                        .checked_add(nombro)
                        .ok_or(Eraro::MisaIommuMapo)?;
                    if nombro == 0 || fino > 1 << 16 || stream_id.checked_add(nombro).is_none() {
                        return Err(Eraro::MisaIommuMapo);
                    }
                    if requester_id >> 8 < unua || (fino - 1) >> 8 > lasta {
                        return Err(Eraro::MisaIommuMapo);
                    }
                    let masko = nodo.iommu_map_masko.unwrap_or(u32::MAX);
                    if !matches!(masko, 0x0000_ffff | u32::MAX) {
                        return Err(Eraro::MisaIommuMapo);
                    }
                    rezulto.mapoj[rezulto.nombro_da_mapoj] = IommuMapo {
                        requester_id,
                        stream_id,
                        nombro,
                        phandle,
                    };
                    rezulto.nombro_da_mapoj += 1;
                }
            }
        } else if enhavas(kongruaj, b"arm,smmu-v3") {
            if rezulto.nombro_da_smmuoj == MAKSAJ_SMMUOJ {
                return Err(Eraro::TroMultajAparatoj);
            }
            let phandle = nodo
                .phandle
                .filter(|p| *p != 0)
                .ok_or(Eraro::DuoblaPhandle)?;
            let iommu_ĉeloj = nodo.iommu_ĉeloj.ok_or(Eraro::MisaIommuĈelo)?;
            if iommu_ĉeloj != 1 {
                return Err(Eraro::MisaIommuĈelo);
            }
            if !nodo.interrompoj {
                return Err(Eraro::MisaInterrompo);
            }
            let (bazo, grando) = reg(datumoj, nodo)?;
            if bazo == 0
                || !bazo.is_multiple_of(4096)
                || grando == 0
                || bazo.checked_add(grando).is_none()
                || bazo.checked_add(grando).is_some_and(|fino| fino > 1 << 40)
                || !(4096..=16 * 1024 * 1024).contains(&grando)
            {
                return Err(Eraro::MisaReg);
            }
            if rezulto.smmuoj().iter().any(|s| {
                s.phandle == phandle || (s.bazo < bazo + grando && bazo < s.bazo + s.longo)
            }) {
                return Err(Eraro::DuoblaPhandle);
            }
            rezulto.smmuoj[rezulto.nombro_da_smmuoj] = Smmu {
                phandle,
                bazo,
                longo: grando,
                iommu_ĉeloj,
            };
            rezulto.nombro_da_smmuoj += 1;
        }
    }

    for (i, mapo) in rezulto.mapoj().iter().enumerate() {
        if !rezulto.smmuoj().iter().any(|s| s.phandle == mapo.phandle) {
            return Err(Eraro::NekonataSmmu);
        }
        if rezulto.mapoj()[..i].iter().any(|antaŭa| {
            antaŭa.requester_id < mapo.requester_id + mapo.nombro
                && mapo.requester_id < antaŭa.requester_id + antaŭa.nombro
        }) {
            return Err(Eraro::KovritaRequesterId);
        }
        let sid_fino = mapo
            .stream_id
            .checked_add(mapo.nombro)
            .ok_or(Eraro::MisaIommuMapo)?;
        if rezulto.mapoj()[..i].iter().any(|antaŭa| {
            antaŭa.phandle == mapo.phandle
                && antaŭa.stream_id < sid_fino
                && mapo.stream_id < antaŭa.stream_id + antaŭa.nombro
        }) {
            return Err(Eraro::KovritaRequesterId);
        }
    }
    for (i, nodo) in nodoj[..nombro_da_nodoj].iter().enumerate() {
        let Some(phandle) = nodo.phandle else {
            continue;
        };
        if nodoj[..i]
            .iter()
            .any(|antaŭa| antaŭa.phandle == Some(phandle))
        {
            return Err(Eraro::DuoblaPhandle);
        }
    }
    Ok(rezulto)
}

fn reg(datumoj: &[u8], nodo: &Nodo) -> Result<(u64, u64), Eraro> {
    let (komenco, longo) = nodo.reg.ok_or(Eraro::MisaReg)?;
    let adresaj = nodo.gepatraj_adresaj_ĉeloj;
    let grandaj = nodo.gepatraj_grandaj_ĉeloj;
    if !(1..=2).contains(&adresaj) || !(1..=2).contains(&grandaj) {
        return Err(Eraro::MisaReg);
    }
    let ero_grando = (adresaj + grandaj) as usize * 4;
    if longo != ero_grando {
        return Err(Eraro::MisaReg);
    }
    let bazo = ĉeloj(datumoj, komenco, adresaj)?;
    let grando = ĉeloj(datumoj, komenco + adresaj as usize * 4, grandaj)?;
    Ok((bazo, grando))
}

fn ĉeloj(datumoj: &[u8], pozicio: usize, nombro: u32) -> Result<u64, Eraro> {
    if !(1..=2).contains(&nombro) {
        return Err(Eraro::MisaReg);
    }
    let mut valoro = 0u64;
    for i in 0..nombro as usize {
        valoro = (valoro << 32) | u64::from(be32(datumoj, pozicio + i * 4)?);
    }
    Ok(valoro)
}

fn be32(datumoj: &[u8], pozicio: usize) -> Result<u32, Eraro> {
    let fino = pozicio.checked_add(4).ok_or(Eraro::MisaGrando)?;
    let bajtoj = datumoj.get(pozicio..fino).ok_or(Eraro::MisaGrando)?;
    Ok(u32::from_be_bytes(
        bajtoj.try_into().expect("longo kontrolita"),
    ))
}

fn enhavas(datumoj: &[u8], serĉata: &[u8]) -> bool {
    datumoj.split(|b| *b == 0).any(|ero| ero == serĉata)
}

#[cfg(test)]
mod testoj {
    use super::*;
    use std::collections::BTreeMap;

    struct Konstruanto {
        strukturo: Vec<u8>,
        ĉenoj: Vec<u8>,
        nomoj: BTreeMap<&'static str, u32>,
        pliaj_iommu_mapoj: Vec<[u32; 4]>,
    }

    impl Konstruanto {
        fn nova() -> Self {
            Self {
                strukturo: Vec::new(),
                ĉenoj: Vec::new(),
                nomoj: BTreeMap::new(),
                pliaj_iommu_mapoj: Vec::new(),
            }
        }

        fn nodo(&mut self, nomo: &str) {
            self.tokeno(1);
            self.strukturo.extend_from_slice(nomo.as_bytes());
            self.strukturo.push(0);
            self.padigi();
        }

        fn fino_nodo(&mut self) {
            self.tokeno(2);
        }

        fn propraĵo(&mut self, nomo: &'static str, valoro: &[u8]) {
            let nomo_off = *self.nomoj.entry(nomo).or_insert_with(|| {
                let off = self.ĉenoj.len() as u32;
                self.ĉenoj.extend_from_slice(nomo.as_bytes());
                self.ĉenoj.push(0);
                off
            });
            self.tokeno(3);
            self.strukturo
                .extend_from_slice(&(valoro.len() as u32).to_be_bytes());
            self.strukturo.extend_from_slice(&nomo_off.to_be_bytes());
            self.strukturo.extend_from_slice(valoro);
            self.padigi();
        }

        fn ĉeloj(&mut self, nomo: &'static str, valoroj: &[u32]) {
            let mut bajtoj = Vec::new();
            for valoro in valoroj {
                bajtoj.extend_from_slice(&valoro.to_be_bytes());
            }
            self.propraĵo(nomo, &bajtoj);
        }

        fn tokeno(&mut self, tokeno: u32) {
            self.strukturo.extend_from_slice(&tokeno.to_be_bytes());
        }

        fn padigi(&mut self) {
            while !self.strukturo.len().is_multiple_of(4) {
                self.strukturo.push(0);
            }
        }

        fn aldoni_iommu_mapon(&mut self, requester_id: u32, stream_id: u32, nombro: u32) {
            self.pliaj_iommu_mapoj
                .push([requester_id, 1, stream_id, nombro]);
        }

        fn fini(mut self, kun_iommu_mapo: bool) -> Vec<u8> {
            self.nodo("");
            self.ĉeloj("#address-cells", &[2]);
            self.ĉeloj("#size-cells", &[2]);

            self.nodo("pcie@3f000000");
            self.propraĵo("compatible", b"pci-host-ecam-generic\0");
            self.ĉeloj("reg", &[0, 0x3f00_0000, 0, 0x1000_0000]);
            self.ĉeloj("bus-range", &[0, 255]);
            if kun_iommu_mapo {
                let mut mapoj = vec![0, 1, 0, 128];
                for mapo in &self.pliaj_iommu_mapoj {
                    mapoj.extend_from_slice(mapo);
                }
                self.ĉeloj("iommu-map", &mapoj);
            }
            self.fino_nodo();

            self.nodo("iommu@9000000");
            self.propraĵo("compatible", b"arm,smmu-v3\0");
            self.ĉeloj("#iommu-cells", &[1]);
            self.ĉeloj("phandle", &[1]);
            self.ĉeloj("reg", &[0, 0x0900_0000, 0, 0x0002_0000]);
            self.ĉeloj("interrupts", &[0, 0x20, 4]);
            self.fino_nodo();

            self.fino_nodo();
            self.tokeno(9);

            let struktura_off = 40u32;
            let ĉeno_off = struktura_off + self.strukturo.len() as u32;
            let tuta = ĉeno_off + self.ĉenoj.len() as u32;
            let mut rezulto = vec![0; 40];
            rezulto[0..4].copy_from_slice(&MAGIO.to_be_bytes());
            rezulto[4..8].copy_from_slice(&tuta.to_be_bytes());
            rezulto[8..12].copy_from_slice(&struktura_off.to_be_bytes());
            rezulto[12..16].copy_from_slice(&ĉeno_off.to_be_bytes());
            rezulto[20..24].copy_from_slice(&17u32.to_be_bytes());
            rezulto[24..28].copy_from_slice(&16u32.to_be_bytes());
            rezulto[32..36].copy_from_slice(&(self.ĉenoj.len() as u32).to_be_bytes());
            rezulto[36..40].copy_from_slice(&(self.strukturo.len() as u32).to_be_bytes());
            rezulto.extend_from_slice(&self.strukturo);
            rezulto.extend_from_slice(&self.ĉenoj);
            rezulto
        }
    }

    #[test]
    fn analizas_ecam_smmu_interrompojn_kaj_requester_id_mapon() {
        let datumoj = Konstruanto::nova().fini(true);
        let analizo = analizi(&datumoj).unwrap();
        assert_eq!(
            analizo.ecamoj(),
            &[Ecam {
                bazo: 0x3f00_0000,
                longo: 0x1000_0000,
                segmento: 0,
                unua_buso: 0,
                lasta_buso: 255
            }]
        );
        assert_eq!(analizo.smmuoj()[0].phandle, 1);
        assert_eq!(
            analizo.mapoj(),
            &[IommuMapo {
                requester_id: 0,
                stream_id: 0,
                nombro: 128,
                phandle: 1
            }]
        );
    }

    #[test]
    fn rifuzas_mapon_al_mankanta_smmu() {
        let mut datumoj = Konstruanto::nova().fini(true);
        let mapo = [0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 128];
        let pos = datumoj.windows(mapo.len()).position(|w| w == mapo).unwrap();
        datumoj[pos + 4..pos + 8].copy_from_slice(&9u32.to_be_bytes());
        assert!(matches!(analizi(&datumoj), Err(Eraro::NekonataSmmu)));
    }

    #[test]
    fn rifuzas_kovritajn_identigilojn_kaj_troajn_mapojn() {
        let mut duobla_rid = Konstruanto::nova();
        duobla_rid.aldoni_iommu_mapon(64, 128, 64);
        assert!(matches!(
            analizi(&duobla_rid.fini(true)),
            Err(Eraro::KovritaRequesterId)
        ));

        let mut duobla_sid = Konstruanto::nova();
        duobla_sid.aldoni_iommu_mapon(128, 64, 64);
        assert!(matches!(
            analizi(&duobla_sid.fini(true)),
            Err(Eraro::KovritaRequesterId)
        ));

        let mut troaj_mapoj = Konstruanto::nova();
        for indeks in 0..MAKSAJ_MAPOJ {
            troaj_mapoj.aldoni_iommu_mapon((indeks + 1) as u32, (indeks + 256) as u32, 1);
        }
        assert!(matches!(
            analizi(&troaj_mapoj.fini(true)),
            Err(Eraro::TroMultajAparatoj)
        ));
    }

    #[test]
    fn rifuzas_tranĉitan_fdt_kaj_misaliniigitan_ecam() {
        let datumoj = Konstruanto::nova().fini(false);
        assert!(matches!(
            analizi(&datumoj[..datumoj.len() - 1]),
            Err(Eraro::MisaGrando)
        ));
        let mut malbona = datumoj;
        let pos = malbona
            .windows(4)
            .position(|w| w == 0x3f00_0000u32.to_be_bytes())
            .unwrap();
        malbona[pos..pos + 4].copy_from_slice(&0x3f00_1000u32.to_be_bytes());
        assert!(matches!(analizi(&malbona), Err(Eraro::MisaReg)));
    }
}
