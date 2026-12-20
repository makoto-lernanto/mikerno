//! Aparata izolado (M20): SBDF-identeco, domajnoj kaj la starta stato de ĉiu
//! PCI-aparato.
//!
//! Ĉi tiu modulo fiksas la komunan kontrakton de M20-A. La reguloj estas puraj
//! kaj testiĝas sur la gastiganto; la aparata legado/skribado de la IOMMU-unuoj
//! (Intel VT-d, AMD-Vi, Arm SMMUv3) loĝas en la arkitekturaj moduloj.
//!
//! La sekureca regulo estas *fail closed*: aparato estas `nefidata` ĝis ĝi
//! estas ligita al sia propra domajno kaj ĉiuj mapoj estas instalitaj kaj
//! malvalidigitaj (`izolita`). Nur `izolita` kaj `aktiva` permesas busan
//! regadon; ĉiu eraro, retiriĝo aŭ IOMMU-misfunkcio kondukas al `malŝaltita`.

use crate::memoro::KADRA_GRANDO;

pub mod acpi;
pub mod fdt;

/// La maksimuma aparata numero en unu PCI-buso (5 bitoj).
pub const MAKSA_APARATO: u8 = 31;
/// La maksimuma funkcia numero de PCI-aparato (3 bitoj).
pub const MAKSA_FUNKCIO: u8 = 7;

/// La identeco de unu PCI-funkcio: segmento, buso, aparato kaj funkcio.
///
/// Aparatoj ne estas kunfandataj laŭ vendor/device ID; la identeco venas el
/// la enumerado kaj restas SBDF por la tuta vivociklo.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Sbdf {
    segmento: u16,
    buso: u8,
    aparato: u8,
    funkcio: u8,
}

impl Sbdf {
    /// Kreas identecon, se la aparata kaj funkcia numeroj enas siajn bitojn.
    pub const fn nova(segmento: u16, buso: u8, aparato: u8, funkcio: u8) -> Option<Self> {
        if aparato > MAKSA_APARATO || funkcio > MAKSA_FUNKCIO {
            return None;
        }
        Some(Self {
            segmento,
            buso,
            aparato,
            funkcio,
        })
    }

    pub const fn segmento(&self) -> u16 {
        self.segmento
    }

    pub const fn buso(&self) -> u8 {
        self.buso
    }

    pub const fn aparato(&self) -> u8 {
        self.aparato
    }

    pub const fn funkcio(&self) -> u8 {
        self.funkcio
    }

    /// La 32-bita valoro, kiun uzas la IOMMU-tabeloj por la requester ID.
    pub const fn valoro(&self) -> u32 {
        ((self.segmento as u32) << 16)
            | ((self.buso as u32) << 8)
            | ((self.aparato as u32) << 3)
            | self.funkcio as u32
    }
}

/// La identigilo de izolita domajno.
///
/// Ĉiu aparato ricevas propran domajnon; nur eksplicite dividita memoro rajtas
/// esti mapita en pli ol unu domajnon.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct DomajnoId(u32);

impl DomajnoId {
    pub const fn nova(valoro: u32) -> Self {
        Self(valoro)
    }

    pub const fn valoro(&self) -> u32 {
        self.0
    }
}

/// IOVA (I/O virtual address), aliniiĝinta al la paĝgrando.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Iova(u64);

impl Iova {
    /// Akceptas nur paĝ-aliniiĝintan adreson.
    pub const fn nova(valoro: u64) -> Option<Self> {
        if !valoro.is_multiple_of(KADRA_GRANDO) {
            return None;
        }
        Some(Self(valoro))
    }

    pub const fn valoro(&self) -> u64 {
        self.0
    }
}

/// La permesoj de unu DMA-mapo.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MapoPermesoj {
    /// La aparato nur legas la mapitajn paĝojn.
    Legi,
    /// La aparato legas kaj skribas.
    LegiSkribi,
}

/// La direkto de aparata aliro, kiun raportas misfunkcio.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AliraDirekto {
    Legado,
    Skribado,
}

/// Unu IOMMU-misfunkcio, kiel ĝin raportas la aparato.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Misfunkcio {
    /// La IOMMU-unuo, kiu raportis la eraron.
    pub unuo: u16,
    pub sbdf: Sbdf,
    pub domajno: DomajnoId,
    /// La nevalida aŭ nemapita IOVA; ĝi neniam estas dereferencata.
    pub iova: u64,
    pub direkto: AliraDirekto,
}

/// La speco de IOMMU-malantaŭo.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum UnuoTipo {
    IntelVtd,
    AmdVi,
    ArmSmmuv3,
}

/// La priskribo de unu malkovrita IOMMU-unuo.
///
/// `bazo` kaj `longo` estas firmware-datumoj; la arkitektura analizilo
/// validigas ilin antaŭ ol skribi al la MMIO.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Unuo {
    pub tipo: UnuoTipo,
    pub bazo: u64,
    pub longo: u64,
}

/// La eraroj de la komuna IOMMU-interfaco.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum IommuEraro {
    /// La unuo aŭ la postulata kapablo ne ekzistas.
    Nesubtenata,
    /// La enigo estas malbonega aŭ kontraŭdira.
    NevalidaEnigo,
    /// La SBDF aŭ la domajno ne estas ligita.
    Neligita,
    /// Tabelo aŭ traduka strukturo estas plena.
    TabeloPlena,
    /// Neniu kadro aŭ kontigua intervalo haveblas.
    NeniuMemoro,
    /// Malvalidigo aŭ atendado ne finiĝis ĝustatempe.
    Tempolimo,
}

/// La komuna interfaco, kiun plenumas la arkitekturaj IOMMU-malantaŭoj.
///
/// La mapado ricevas nur IOVA-intervalon kaj la *kernajn* kadrojn, kiujn la
/// DMA-mapilo jam alokis kaj posedas. Uzanta procezo neniam provizas fizikan
/// adreson; Ring 3 vidas nur virtualajn adresojn.
pub trait Iommu {
    /// La malkovritaj kaj validigitaj unuoj de ĉi tiu malantaŭo.
    fn unuoj(&self) -> &[Unuo];

    /// Ligas la funkcian identecon al domajno, kiu komenciĝas kiel *deny all*.
    fn ligi(&mut self, sbdf: Sbdf, domajno: DomajnoId) -> Result<(), IommuEraro>;

    /// Instalas tradukon por la IOVA-intervalo al la donitaj kernaj kadroj.
    fn mapigi(
        &mut self,
        domajno: DomajnoId,
        iova: Iova,
        kadroj: &[u64],
        permesoj: MapoPermesoj,
    ) -> Result<(), IommuEraro>;

    /// Forigas tradukon; la alvokanto certas, ke la DMA finiĝis.
    fn malmapigi(&mut self, domajno: DomajnoId, iova: Iova, longo: u64) -> Result<(), IommuEraro>;

    /// Malvalidigas la kaŝmemorigitajn tradukojn de la intervalo.
    fn malvalidigi(&mut self, domajno: DomajnoId, iova: Iova, longo: u64)
    -> Result<(), IommuEraro>;

    /// Legas la sekvan atendan misfunkcion, se ekzistas.
    fn misfunkcio(&mut self) -> Option<Misfunkcio>;

    /// Malŝaltas la aparaton; busa regado restas malŝaltita.
    fn malŝalti(&mut self, sbdf: Sbdf) -> Result<(), IommuEraro>;
}

/// La starta stato de unu aparato.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AparataStato {
    /// Nekonata aŭ neidentigita; busa regado estas malŝaltita.
    Nefidata,
    /// Ligita al sia domajno, mapita kaj malvalidigita; busa regado rajtas
    /// esti ŝaltita.
    Izolita,
    /// La ŝoforo funkciigas la aparaton.
    Aktiva,
    /// Eraro, retiriĝo aŭ IOMMU-misfunkcio; busa regado estas malŝaltita.
    Malŝaltita,
}

/// Ĉu la stato permesas busan regadon?
pub const fn busa_regado_permesita(stato: AparataStato) -> bool {
    matches!(stato, AparataStato::Izolita | AparataStato::Aktiva)
}

/// La eraroj de la aparata stato-maŝino.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StatoEraro {
    /// La transiro ne validas en la nuna stato.
    NevalidaTransiro,
    /// Misfunkcio raportita por alia aparato.
    FremdaMisfunkcio,
}

/// La stato de unu aparato en la starta kontrakto.
#[derive(Clone, Copy, Debug)]
pub struct Aparato {
    sbdf: Sbdf,
    stato: AparataStato,
    domajno: Option<DomajnoId>,
}

impl Aparato {
    /// Nekonata aparato komenciĝas `nefidata`, sen domajno kaj sen busa
    /// regado.
    pub const fn nova(sbdf: Sbdf) -> Self {
        Self {
            sbdf,
            stato: AparataStato::Nefidata,
            domajno: None,
        }
    }

    pub const fn sbdf(&self) -> Sbdf {
        self.sbdf
    }

    pub const fn stato(&self) -> AparataStato {
        self.stato
    }

    pub const fn domajno(&self) -> Option<DomajnoId> {
        self.domajno
    }

    /// La sola permeso ŝalti busan regadon venas el la stato.
    pub const fn busa_regado(&self) -> bool {
        busa_regado_permesita(self.stato)
    }

    /// Transiras al `izolita` post sukcesa ligo, mapado kaj malvalidigo.
    ///
    /// Nur `nefidata` aparato povas esti izolita; refoja transiro aŭ provo
    /// revivigi `malŝaltitan` aparaton estas rifuzataj.
    pub fn izoli(&mut self, domajno: DomajnoId) -> Result<(), StatoEraro> {
        if self.stato != AparataStato::Nefidata {
            return Err(StatoEraro::NevalidaTransiro);
        }
        self.domajno = Some(domajno);
        self.stato = AparataStato::Izolita;
        Ok(())
    }

    /// La ŝoforo ekfunkciigas aparaton, kiu jam estas `izolita`.
    pub fn starti(&mut self) -> Result<(), StatoEraro> {
        if self.stato != AparataStato::Izolita {
            return Err(StatoEraro::NevalidaTransiro);
        }
        self.stato = AparataStato::Aktiva;
        Ok(())
    }

    /// Malŝaltas la aparaton pro eraro, retiriĝo aŭ administra decido.
    ///
    /// La transiro estas idempota kaj forigas la domajnligon.
    pub fn malŝalti(&mut self) {
        self.stato = AparataStato::Malŝaltita;
        self.domajno = None;
    }

    /// Traktas IOMMU-misfunkcion: nur la kulpa aparato malŝaltiĝas.
    pub fn misfunkcio(&mut self, misfunkcio: Misfunkcio) -> Result<(), StatoEraro> {
        if misfunkcio.sbdf != self.sbdf {
            return Err(StatoEraro::FremdaMisfunkcio);
        }
        self.malŝalti();
        Ok(())
    }
}

#[cfg(test)]
mod testoj {
    use super::*;

    fn aparato() -> Aparato {
        Aparato::nova(Sbdf::nova(0, 0, 3, 0).unwrap())
    }

    fn misfunkcio(sbdf: Sbdf) -> Misfunkcio {
        Misfunkcio {
            unuo: 0,
            sbdf,
            domajno: DomajnoId::nova(1),
            iova: 0x4000,
            direkto: AliraDirekto::Skribado,
        }
    }

    #[test]
    fn nova_aparato_estas_nefidata_kaj_sen_busa_regado() {
        let aparato = aparato();
        assert_eq!(aparato.stato(), AparataStato::Nefidata);
        assert_eq!(aparato.domajno(), None);
        assert!(!aparato.busa_regado());
    }

    #[test]
    fn izolita_kaj_aktiva_rajtas_busan_regadon() {
        assert!(busa_regado_permesita(AparataStato::Izolita));
        assert!(busa_regado_permesita(AparataStato::Aktiva));

        let mut aparato = aparato();
        aparato.izoli(DomajnoId::nova(7)).unwrap();
        assert!(aparato.busa_regado());
        aparato.starti().unwrap();
        assert!(aparato.busa_regado());
    }

    #[test]
    fn ĉiu_erara_aŭ_nekonata_stato_lasas_busan_regadon_malŝaltita() {
        for stato in [
            AparataStato::Nefidata,
            AparataStato::Izolita,
            AparataStato::Aktiva,
            AparataStato::Malŝaltita,
        ] {
            let permesita = matches!(stato, AparataStato::Izolita | AparataStato::Aktiva);
            assert_eq!(busa_regado_permesita(stato), permesita);
        }
        assert!(!busa_regado_permesita(AparataStato::Nefidata));
        assert!(!busa_regado_permesita(AparataStato::Malŝaltita));
    }

    #[test]
    fn ŝoforo_ne_startas_antaŭ_izolo() {
        let mut aparato = aparato();
        assert_eq!(aparato.starti(), Err(StatoEraro::NevalidaTransiro));
        assert_eq!(aparato.stato(), AparataStato::Nefidata);
        assert!(!aparato.busa_regado());
    }

    #[test]
    fn duobla_izolo_estas_rifuzata() {
        let mut aparato = aparato();
        aparato.izoli(DomajnoId::nova(1)).unwrap();
        assert_eq!(
            aparato.izoli(DomajnoId::nova(2)),
            Err(StatoEraro::NevalidaTransiro)
        );
        assert_eq!(aparato.domajno(), Some(DomajnoId::nova(1)));
    }

    #[test]
    fn malfunkcio_malŝaltas_nur_la_kulpan_aparaton() {
        let mut aparato = aparato();
        aparato.izoli(DomajnoId::nova(1)).unwrap();
        aparato.starti().unwrap();

        let fremda = Sbdf::nova(0, 0, 4, 0).unwrap();
        assert_eq!(
            aparato.misfunkcio(misfunkcio(fremda)),
            Err(StatoEraro::FremdaMisfunkcio)
        );
        assert_eq!(aparato.stato(), AparataStato::Aktiva);

        aparato.misfunkcio(misfunkcio(aparato.sbdf())).unwrap();
        assert_eq!(aparato.stato(), AparataStato::Malŝaltita);
        assert_eq!(aparato.domajno(), None);
        assert!(!aparato.busa_regado());
    }

    #[test]
    fn malŝaltita_aparato_ne_reizoliĝas() {
        let mut aparato = aparato();
        aparato.izoli(DomajnoId::nova(1)).unwrap();
        aparato.starti().unwrap();
        aparato.malŝalti();

        assert_eq!(
            aparato.izoli(DomajnoId::nova(2)),
            Err(StatoEraro::NevalidaTransiro)
        );
        assert!(!aparato.busa_regado());
    }

    #[test]
    fn sbdf_rifuzas_valorojn_ekster_la_kampoj() {
        assert!(Sbdf::nova(0, 0, MAKSA_APARATO, MAKSA_FUNKCIO).is_some());
        assert_eq!(Sbdf::nova(0, 0, MAKSA_APARATO + 1, 0), None);
        assert_eq!(Sbdf::nova(0, 0, 0, MAKSA_FUNKCIO + 1), None);
    }

    #[test]
    fn sbdf_valoro_pakas_la_kvar_kampojn() {
        let sbdf = Sbdf::nova(1, 2, 3, 4).unwrap();
        assert_eq!(sbdf.valoro(), 0x0001_021c);
        assert_eq!(sbdf.segmento(), 1);
        assert_eq!(sbdf.buso(), 2);
        assert_eq!(sbdf.aparato(), 3);
        assert_eq!(sbdf.funkcio(), 4);
    }

    #[test]
    fn iova_postulas_paĝan_aliniiĝon() {
        assert_eq!(Iova::nova(0x1000).map(|iova| iova.valoro()), Some(0x1000));
        assert_eq!(Iova::nova(0x1800), None);
    }
}
