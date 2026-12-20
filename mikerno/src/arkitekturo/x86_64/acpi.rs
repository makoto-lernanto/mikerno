//! Sekura legado de la ACPI-radiko kaj M20-tabeloj el praŝarĝila memoro.

use core::slice;

use kernologiko::aparata_izolado::acpi as analizo;

use crate::memoro::{EniraInformo, RegionaTipo};

const MAKSIMA_FIZIKA_ADRESO: u64 = 1 << 32;
const MAKSIMA_TABELO: usize = 1024 * 1024;
const MAKSAJ_RADIKAJ_EĴOJ: usize = 64;

/// Raportu validigitajn ACPI-tabelojn sen tuŝi la registrojn de IOMMU-MMIO.
pub fn raporti(informo: &EniraInformo) {
    let Some(rsdp_adreso) = informo.rsdp_adreso else {
        crate::skribu!("[aparato] ACPI-RSDP mankas; IOMMU-malkovro nevalidigita\n");
        return;
    };
    let Some(rsdp_v1) = legi(informo, rsdp_adreso, 20) else {
        crate::skribu!("[aparato] ACPI-RSDP ekster rezervita memoro; malkovro rifuzita\n");
        return;
    };
    let rsdp_longo = if rsdp_v1[15] == 0 {
        20
    } else {
        let Some(rsdp_kapo) = legi(informo, rsdp_adreso, 36) else {
            crate::skribu!("[aparato] ACPI-RSDP v2-kapo ne atingebla; malkovro rifuzita\n");
            return;
        };
        u32::from_le_bytes(rsdp_kapo[20..24].try_into().expect("RSDP-kapo")) as usize
    };
    if !(20..=4096).contains(&rsdp_longo) {
        crate::skribu!("[aparato] ACPI-RSDP havas nevalidan longon\n");
        return;
    }
    let Some(rsdp_datumoj) = legi(informo, rsdp_adreso, rsdp_longo) else {
        crate::skribu!("[aparato] ACPI-RSDP longo ne atingebla; malkovro rifuzita\n");
        return;
    };
    let radiko = match analizo::rsdp(rsdp_datumoj) {
        Ok(radiko) => radiko,
        Err(eraro) => {
            crate::skribu!(
                "[aparato] ACPI-RSDP malvalida ({:?}); malkovro rifuzita\n",
                eraro
            );
            return;
        }
    };
    let (radika_adreso, atendata_subskribo) = match radiko.xsdt {
        Some(adreso) if adreso != 0 => (adreso, *b"XSDT"),
        _ if radiko.rsdt != 0 => (u64::from(radiko.rsdt), *b"RSDT"),
        _ => {
            crate::skribu!("[aparato] ACPI-radika adreso mankas; malkovro rifuzita\n");
            return;
        }
    };
    let Some(radika_kapo) = legi(informo, radika_adreso, 36) else {
        crate::skribu!("[aparato] ACPI-radiko ekster rezervita memoro; malkovro rifuzita\n");
        return;
    };
    if radika_kapo[..4] != atendata_subskribo {
        crate::skribu!("[aparato] ACPI-radika tipo malkongruas kun RSDP\n");
        return;
    }
    let radika_longo = u32::from_le_bytes(radika_kapo[4..8].try_into().expect("SDT-kapo")) as usize;
    let Some(radika_datumoj) = legi(informo, radika_adreso, radika_longo) else {
        crate::skribu!("[aparato] ACPI-radiko havas nevalidan intervalon\n");
        return;
    };
    let mut adresoj = [0u64; MAKSAJ_RADIKAJ_EĴOJ];
    let nombro = match analizo::radikaj_adresoj(radika_datumoj, &mut adresoj) {
        Ok(nombro) => nombro,
        Err(eraro) => {
            crate::skribu!("[aparato] ACPI-radiko malvalida ({:?})\n", eraro);
            return;
        }
    };

    let mut vidis_dmar = false;
    let mut vidis_ivrs = false;
    for adreso in &adresoj[..nombro] {
        let Some(kapo) = legi(informo, *adreso, 36) else {
            crate::skribu!("[aparato] ACPI-tabelo ekster rezervita memoro\n");
            continue;
        };
        let longo = u32::from_le_bytes(kapo[4..8].try_into().expect("SDT-kapo")) as usize;
        if !(36..=MAKSIMA_TABELO).contains(&longo) {
            crate::skribu!("[aparato] ACPI-tabelo kun nevalida longo\n");
            continue;
        }
        let Some(datumoj) = legi(informo, *adreso, longo) else {
            crate::skribu!("[aparato] ACPI-tabelo transiras rezervitan regionon\n");
            continue;
        };
        let tabelo = match analizo::tabelo(datumoj) {
            Ok(tabelo) => tabelo,
            Err(eraro) => {
                crate::skribu!("[aparato] ACPI-tabelo malvalida ({:?})\n", eraro);
                continue;
            }
        };
        match &tabelo.subskribo {
            b"DMAR" => match analizo::dmar(datumoj) {
                Ok(dmar) => {
                    vidis_dmar = true;
                    crate::skribu!(
                        "[aparato] ACPI DMAR: {} remap-unuoj, tabelo validigita\n",
                        dmar.unuoj().len()
                    );
                }
                Err(eraro) => crate::skribu!("[aparato] DMAR malvalida ({:?})\n", eraro),
            },
            b"IVRS" => match analizo::ivrs(datumoj) {
                Ok(ivrs) => {
                    vidis_ivrs = true;
                    crate::skribu!(
                        "[aparato] ACPI IVRS: {} remap-unuoj, tabelo validigita\n",
                        ivrs.unuoj().len()
                    );
                }
                Err(eraro) => crate::skribu!("[aparato] IVRS malvalida ({:?})\n", eraro),
            },
            b"MCFG" => match analizo::mcfg(datumoj) {
                Ok(mcfg) => {
                    crate::skribu!(
                        "[aparato] ACPI MCFG: {} ECAM-regionoj validigitaj\n",
                        mcfg.regionoj().len()
                    );
                }
                Err(eraro) => crate::skribu!("[aparato] MCFG malvalida ({:?})\n", eraro),
            },
            _ => {}
        }
    }
    if !vidis_dmar && !vidis_ivrs {
        crate::skribu!("[aparato] ACPI IOMMU-tabelo mankas; DMA-izolado ne validigita\n");
    }
    crate::skribu!("[aparato] PCI-konfiguro: busoj 0..255, nur segmento 0 per 0xCF8/0xCFC\n");
}

fn legi(informo: &EniraInformo, adreso: u64, longo: usize) -> Option<&'static [u8]> {
    let fino = adreso.checked_add(longo as u64)?;
    if adreso == 0 || fino > MAKSIMA_FIZIKA_ADRESO || longo == 0 {
        return None;
    }
    let ene_de = |komenco: u64, regiona_longo: u64| {
        komenco
            .checked_add(regiona_longo)
            .is_some_and(|regiona_fino| adreso >= komenco && fino <= regiona_fino)
    };
    let rezervita = informo.memora_mapo.regionoj().iter().any(|regiono| {
        regiono.tipo != RegionaTipo::Uzebla && ene_de(regiono.komenco, regiono.longo)
    }) || informo
        .rezervindaj
        .iter()
        .any(|regiono| ene_de(regiono.komenco, regiono.longo));
    if !rezervita {
        return None;
    }
    // SAFETY: la fizika intervalo estas sub la identeca maplimo kaj tute
    // ene de neuzebla firmvar-regiono kontrolita per la praŝarĝila memormapo.
    Some(unsafe { slice::from_raw_parts(adreso as *const u8, longo) })
}
