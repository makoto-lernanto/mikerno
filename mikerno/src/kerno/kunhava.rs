//! Kunhava memoro kaj frambufa kapablo por ABI 3.

use libmikerno::{FrambufaInformo, Tenilo};

use crate::interrompo::InterrompaGardo;
use crate::kerno::procezo::MAKSAJ_PROCEZOJ;
use crate::kerno::sistemvoko::{
    MALĜUSTA_ARG, NE_TROVITA, NENIU_MEMORO, NEPERMITITA, TABELO_PLENA
};
use crate::memoro::KADRA_GRANDO;
use crate::memoro::kadro::{KadraAlokilo, Kadro};
use crate::memoro::virtuala::{FizikaAdreso, PaĝaPermesoj, PaĝaTablo, VirtuaAdreso};

pub const MAKSA_KUNHAVA_GRANDO: usize = 64 * 1024 * 1024;
pub const MAKSAJ_KUNHAVAJ: usize = 64;
pub const MAKSAJ_MAPOJ_PO_PROCEZO: usize = 80;
pub const KUNHAVA_BAZO: u64 = 0x0000_0010_0000_0000;
pub const KUNHAVA_FINO: u64 = 0x0000_0020_0000_0000;
pub const FRAMBUFA_BAZO: u64 = KUNHAVA_FINO;
pub const FRAMBUFA_LIMGRANDO: u64 = 64 * 1024 * 1024;

pub const TIPO_KUNHAVA: u8 = 1;
pub const TIPO_FRAMBUFO: u8 = 2;

const MAKSAJ_MAPOJ: usize = MAKSAJ_PROCEZOJ * MAKSAJ_MAPOJ_PO_PROCEZO;

#[derive(Clone, Copy)]
pub struct KunhavaObjekto {
    aktiva: bool,
    posedanto: u64,
    logika_grando: usize,
    referencoj: u16,
    unua_kadro: Option<Kadro>,
}

impl KunhavaObjekto {
    const fn libera() -> Self {
        Self {
            aktiva: false,
            posedanto: 0,
            logika_grando: 0,
            referencoj: 0,
            unua_kadro: None,
        }
    }

    pub fn logika_grando(&self) -> usize {
        self.logika_grando
    }

    pub fn fizika_bazo(&self) -> Option<u64> {
        self.unua_kadro.map(|kadro| kadro.adreso())
    }
}

#[derive(Clone, Copy)]
struct KunhavaMapado {
    aktiva: bool,
    procezo: u64,
    objekto: u8,
    tenilo: u32,
    fendo: u16,
}

impl KunhavaMapado {
    const fn libera() -> Self {
        Self {
            aktiva: false,
            procezo: 0,
            objekto: 0,
            tenilo: 0,
            fendo: 0,
        }
    }

    fn virtu_bazo(&self) -> u64 {
        KUNHAVA_BAZO + self.fendo as u64 * MAKSA_KUNHAVA_GRANDO as u64
    }
}

#[derive(Clone, Copy)]
struct FrambufaStato {
    fizika: FrambufaInformo,
    mapanto: Option<u64>,
    mapita: bool,
}

pub(crate) static OBJEKTOJ: crate::kunhavigita::Kunhavigita<[KunhavaObjekto; MAKSAJ_KUNHAVAJ]> =
    crate::kunhavigita::Kunhavigita::nova([const { KunhavaObjekto::libera() }; MAKSAJ_KUNHAVAJ]);
static MAPADOJ: crate::kunhavigita::Kunhavigita<[KunhavaMapado; MAKSAJ_MAPOJ]> =
    crate::kunhavigita::Kunhavigita::nova([const { KunhavaMapado::libera() }; MAKSAJ_MAPOJ]);
static FRAMBUFO: crate::kunhavigita::Kunhavigita<Option<FrambufaStato>> =
    crate::kunhavigita::Kunhavigita::nova(None);

/// Kreu nuligitan, kontiguan memorobjekton.
pub fn krei(grando: usize, posedanto: u64, alokilo: &mut KadraAlokilo) -> Result<u8, isize> {
    if grando == 0 || grando > MAKSA_KUNHAVA_GRANDO || posedanto == 0 {
        return Err(MALĜUSTA_ARG as isize);
    }
    let _gardo = InterrompaGardo::nova();
    let tablo = unsafe { &mut *OBJEKTOJ.akiri() };
    let indekso = tablo
        .iter()
        .position(|objekto| !objekto.aktiva)
        .ok_or(TABELO_PLENA as isize)?;
    let paĝoj = grando.div_ceil(KADRA_GRANDO as usize);
    let unua = alokilo
        .aloki_kontiguajn(paĝoj)
        .ok_or(NENIU_MEMORO as isize)?;
    for paĝo in 0..paĝoj {
        let kadro = Kadro::el_indekso(unua.indekso() as u64 + paĝo as u64);
        // SAFETY: la kontiguaj kadroj estas posedataj de ĉi tiu objekto kaj
        // troviĝas en la identeca mapo de la unuaj 4 GiB.
        unsafe {
            core::ptr::write_bytes(kadro.adreso() as *mut u8, 0, KADRA_GRANDO as usize);
        }
    }
    tablo[indekso] = KunhavaObjekto {
        aktiva: true,
        posedanto,
        logika_grando: grando,
        referencoj: 1,
        unua_kadro: Some(unua),
    };
    Ok(indekso as u8)
}

pub fn objekto(indekso: u8) -> Option<KunhavaObjekto> {
    let tablo = unsafe { &*OBJEKTOJ.akiri() };
    let objekto = tablo.get(indekso as usize)?;
    objekto.aktiva.then_some(*objekto)
}

pub fn forigu_objekton(indekso: u8, alokilo: &mut KadraAlokilo) {
    let Some(objekto) = objekto(indekso) else {
        return;
    };
    if !mapoj_de_objekto(indekso).iter().all(Option::is_none) {
        return;
    }
    liberigi_objekton(indekso, objekto, alokilo);
}

pub fn pliigi_referencon(indekso: u8) -> bool {
    let _gardo = InterrompaGardo::nova();
    let tablo = unsafe { &mut *OBJEKTOJ.akiri() };
    let Some(objekto) = tablo.get_mut(indekso as usize) else {
        return false;
    };
    if !objekto.aktiva || objekto.referencoj == u16::MAX {
        return false;
    }
    objekto.referencoj += 1;
    true
}

pub fn malpliigi_referencon(indekso: u8) -> bool {
    let _gardo = InterrompaGardo::nova();
    let tablo = unsafe { &mut *OBJEKTOJ.akiri() };
    let Some(objekto) = tablo.get_mut(indekso as usize) else {
        return false;
    };
    if !objekto.aktiva || objekto.referencoj == 0 {
        return false;
    }
    objekto.referencoj -= 1;
    true
}

pub fn posedanto(indekso: u8) -> Option<u64> {
    objekto(indekso).map(|objekto| objekto.posedanto)
}

pub fn rezervi_mapadon(procezo: u64, objekto: u8, tenilo: Tenilo) -> Result<(usize, u64), isize> {
    let _gardo = InterrompaGardo::nova();
    let tablo = unsafe { &mut *MAPADOJ.akiri() };
    if tablo.iter().any(|mapado| {
        mapado.aktiva && mapado.procezo == procezo && mapado.tenilo == tenilo.nombro()
    }) {
        return Err(NE_TROVITA as isize);
    }
    let uzataj = tablo
        .iter()
        .filter(|mapado| mapado.aktiva && mapado.procezo == procezo)
        .count();
    if uzataj >= MAKSAJ_MAPOJ_PO_PROCEZO {
        return Err(TABELO_PLENA as isize);
    }
    let (fendo, mapado) = tablo
        .iter_mut()
        .enumerate()
        .find(|(_, mapado)| !mapado.aktiva)
        .ok_or(TABELO_PLENA as isize)?;
    let objekto_bazo = KUNHAVA_BAZO + fendo as u64 * MAKSA_KUNHAVA_GRANDO as u64;
    if objekto_bazo + MAKSA_KUNHAVA_GRANDO as u64 > KUNHAVA_FINO {
        return Err(TABELO_PLENA as isize);
    }
    *mapado = KunhavaMapado {
        aktiva: true,
        procezo,
        objekto,
        tenilo: tenilo.nombro(),
        fendo: fendo as u16,
    };
    Ok((fendo, objekto_bazo))
}

pub fn forigu_mapadon(procezo: u64, tenilo: Tenilo) -> Option<(u8, u64, usize)> {
    let _gardo = InterrompaGardo::nova();
    let tablo = unsafe { &mut *MAPADOJ.akiri() };
    let mapado = tablo.iter_mut().find(|mapado| {
        mapado.aktiva && mapado.procezo == procezo && mapado.tenilo == tenilo.nombro()
    })?;
    let rezulto = (mapado.objekto, mapado.virtu_bazo(), mapado.fendo as usize);
    *mapado = KunhavaMapado::libera();
    Some(rezulto)
}

pub fn mapoj_por(procezo: u64) -> [Option<(u8, u64, usize)>; MAKSAJ_MAPOJ] {
    let tablo = unsafe { &*MAPADOJ.akiri() };
    core::array::from_fn(|indekso| {
        let mapado = tablo[indekso];
        (mapado.aktiva && mapado.procezo == procezo).then_some((
            mapado.objekto,
            mapado.virtu_bazo(),
            mapado.fendo as usize,
        ))
    })
}

pub fn mapoj_de_objekto(objekto: u8) -> [Option<(u64, u64, usize)>; MAKSAJ_MAPOJ] {
    let tablo = unsafe { &*MAPADOJ.akiri() };
    core::array::from_fn(|indekso| {
        let mapado = tablo[indekso];
        (mapado.aktiva && mapado.objekto == objekto).then_some((
            mapado.procezo,
            mapado.virtu_bazo(),
            mapado.fendo as usize,
        ))
    })
}

pub fn nuligi_mapadon(indekso: usize) {
    if let Some(mapado) = unsafe { (&mut *MAPADOJ.akiri()).get_mut(indekso) } {
        *mapado = KunhavaMapado::libera();
    }
}

pub fn revoki_objekton(indekso: u8, alokilo: &mut KadraAlokilo) -> Result<(), ()> {
    let _gardo = InterrompaGardo::nova();
    let Some(objekto) = objekto(indekso) else {
        return Err(());
    };
    let paĝoj = objekto.logika_grando.div_ceil(KADRA_GRANDO as usize);
    for (procezo, bazo, fendo) in mapoj_de_objekto(indekso).into_iter().flatten() {
        if let Some(procezo) = crate::kerno::procezo::akiri(procezo) {
            procezo
                .spaco()
                .malmapi_uzantan_intervalon(
                    VirtuaAdreso::nova(bazo),
                    paĝoj * KADRA_GRANDO as usize,
                    alokilo,
                )
                .map_err(|_| ())?;
        }
        nuligi_mapadon(fendo);
    }
    crate::kerno::ik::revoku_objektajn_kapablojn(TIPO_KUNHAVA, indekso);
    liberigi_objekton(indekso, objekto, alokilo);
    Ok(())
}

fn liberigi_objekton(indekso: u8, objekto: KunhavaObjekto, alokilo: &mut KadraAlokilo) {
    let paĝoj = objekto.logika_grando.div_ceil(KADRA_GRANDO as usize);
    if let Some(unua) = objekto.unua_kadro {
        for paĝo in 0..paĝoj {
            alokilo.liberigi(Kadro::el_indekso(unua.indekso() as u64 + paĝo as u64));
        }
    }
    unsafe { (&mut *OBJEKTOJ.akiri())[indekso as usize] = KunhavaObjekto::libera() };
}

/// Forigu la mapadojn de la procezo antaŭ la detruo de ĝia paĝtabelo.
pub fn purigi_procezon(procezo: u64, alokilo: &mut KadraAlokilo) -> Result<(), ()> {
    let _gardo = InterrompaGardo::nova();
    let propraj = mapoj_por(procezo);
    for (_, bazo, fendo) in propraj.into_iter().flatten() {
        if let Some(p) = crate::kerno::procezo::akiri(procezo) {
            let objekto_id = unsafe { (&*MAPADOJ.akiri())[fendo].objekto };
            if let Some(objekto) = objekto(objekto_id) {
                let longo =
                    objekto.logika_grando.div_ceil(KADRA_GRANDO as usize) * KADRA_GRANDO as usize;
                p.spaco()
                    .malmapi_uzantan_intervalon(VirtuaAdreso::nova(bazo), longo, alokilo)
                    .map_err(|_| ())?;
            }
        }
        nuligi_mapadon(fendo);
    }
    for objekto_id in 0..MAKSAJ_KUNHAVAJ as u8 {
        if posedanto(objekto_id) == Some(procezo) {
            revoki_objekton(objekto_id, alokilo)?;
        }
    }
    liberigi_frambufan_mapadon(procezo, alokilo)?;
    Ok(())
}

pub fn sumo_mapitaj_bajtoj(procezo: u64) -> u64 {
    let mut totalo = 0u64;
    let mut jam_viditaj = [false; MAKSAJ_KUNHAVAJ];
    for (objekto_id, _, _) in mapoj_por(procezo).into_iter().flatten() {
        let indekso = objekto_id as usize;
        if indekso < jam_viditaj.len()
            && !jam_viditaj[indekso]
            && let Some(objekto) = objekto(objekto_id)
        {
            totalo = totalo.saturating_add(objekto.logika_grando as u64);
            jam_viditaj[indekso] = true;
        }
    }
    totalo
}

pub fn agordi_frambufon(informo: crate::ekrano::FrambufaInformo) {
    let grando = (informo.paŝo as u64).checked_mul(informo.alto as u64);
    let valida = informo.bazo != 0
        && informo.bazo.is_multiple_of(KADRA_GRANDO)
        && informo.bitoj_po_pikselo == 32
        && informo.paŝo as u64 >= informo.larĝo as u64 * 4
        && grando.is_some_and(|grando| grando != 0 && grando <= FRAMBUFA_LIMGRANDO);
    let stato = unsafe { &mut *FRAMBUFO.akiri() };
    *stato = valida.then_some(FrambufaStato {
        fizika: FrambufaInformo {
            bazo: informo.bazo,
            larĝo: informo.larĝo,
            alto: informo.alto,
            paŝo: informo.paŝo,
            bitoj_po_pikselo: informo.bitoj_po_pikselo,
            ruĝa: informo.ruĝa,
            verda: informo.verda,
            blua: informo.blua,
        },
        mapanto: None,
        mapita: false,
    });
}

pub fn frambufa_fizika_informo() -> Option<FrambufaInformo> {
    unsafe { &*FRAMBUFO.akiri() }
        .as_ref()
        .map(|stato| stato.fizika)
}

pub fn rezervi_frambufan_mapadon(procezo: u64) -> Result<(u64, FrambufaInformo), isize> {
    let _gardo = InterrompaGardo::nova();
    let stato = unsafe { &mut *FRAMBUFO.akiri() };
    let stato = stato.as_mut().ok_or(NEPERMITITA as isize)?;
    if stato.mapita {
        return Err(NE_TROVITA as isize);
    }
    if stato.mapanto.is_some_and(|mapanto| mapanto != procezo) {
        return Err(NEPERMITITA as isize);
    }
    Ok((FRAMBUFA_BAZO, stato.fizika))
}

pub fn konfirmi_frambufan_mapadon(procezo: u64) {
    let _gardo = InterrompaGardo::nova();
    if let Some(stato) = unsafe { (&mut *FRAMBUFO.akiri()).as_mut() } {
        stato.mapanto = Some(procezo);
        stato.mapita = true;
    }
}

pub fn liberigi_frambufan_mapadon(procezo: u64, alokilo: &mut KadraAlokilo) -> Result<(), ()> {
    let _gardo = InterrompaGardo::nova();
    let stato = unsafe { &mut *FRAMBUFO.akiri() };
    let Some(stato) = stato.as_mut() else {
        return Ok(());
    };
    if stato.mapanto != Some(procezo) || !stato.mapita {
        return Ok(());
    }
    let grando = (stato.fizika.paŝo as usize)
        .checked_mul(stato.fizika.alto as usize)
        .ok_or(())?
        .div_ceil(KADRA_GRANDO as usize)
        * KADRA_GRANDO as usize;
    let Some(p) = crate::kerno::procezo::akiri(procezo) else {
        stato.mapanto = None;
        stato.mapita = false;
        return Ok(());
    };
    p.spaco()
        .malmapi_uzantan_intervalon(VirtuaAdreso::nova(FRAMBUFA_BAZO), grando, alokilo)
        .map_err(|_| ())?;
    stato.mapanto = None;
    stato.mapita = false;
    Ok(())
}

pub fn mapi_frambufon(procezo: u64, alokilo: &mut KadraAlokilo) -> Result<FrambufaInformo, isize> {
    let (virtuala, mut informo) = rezervi_frambufan_mapadon(procezo)?;
    let longo = (informo.paŝo as usize)
        .checked_mul(informo.alto as usize)
        .ok_or(MALĜUSTA_ARG as isize)?;
    let paĝa_longo = longo.div_ceil(KADRA_GRANDO as usize) * KADRA_GRANDO as usize;
    let Some(p) = crate::kerno::procezo::akiri(procezo) else {
        return Err(NE_TROVITA as isize);
    };
    let permesoj = frambufaj_permesoj();
    let mut mapita = 0usize;
    while mapita < paĝa_longo {
        if p.spaco()
            .mapi_uzantan(
                VirtuaAdreso::nova(virtuala + mapita as u64),
                FizikaAdreso::nova(informo.bazo + mapita as u64),
                permesoj,
                alokilo,
            )
            .is_err()
        {
            let _ =
                p.spaco()
                    .malmapi_uzantan_intervalon(VirtuaAdreso::nova(virtuala), mapita, alokilo);
            return Err(NENIU_MEMORO as isize);
        }
        mapita += KADRA_GRANDO as usize;
    }
    informo.bazo = virtuala;
    konfirmi_frambufan_mapadon(procezo);
    Ok(informo)
}

#[cfg(target_arch = "x86_64")]
fn frambufaj_permesoj() -> PaĝaPermesoj {
    PaĝaPermesoj {
        uzanta: true,
        ..PaĝaPermesoj::SKRIBA_SENKAŜE
    }
}

#[cfg(target_arch = "aarch64")]
fn frambufaj_permesoj() -> PaĝaPermesoj {
    PaĝaPermesoj {
        uzanta: true,
        ..PaĝaPermesoj::UZANTA_DATUMOJ
    }
}

#[cfg(test)]
mod testoj {
    use super::*;

    #[test]
    fn virtualaj_fenestroj_ne_interkovras() {
        assert_eq!(KUNHAVA_BAZO, 64 * 1024 * 1024 * 1024);
        assert_eq!(KUNHAVA_FINO, 128 * 1024 * 1024 * 1024);
        assert!(KUNHAVA_BAZO + MAKSAJ_MAPOJ as u64 * MAKSA_KUNHAVA_GRANDO as u64 <= KUNHAVA_FINO);
        assert!(FRAMBUFA_BAZO + FRAMBUFA_LIMGRANDO <= crate::memoro::virtuala::UZANTA_FINO);
    }
}
