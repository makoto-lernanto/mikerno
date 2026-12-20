//! Lega PCI-enumerado per la ECAM-regionoj validigitaj el FDT.

use core::ptr::read_volatile;

use kernologiko::aparata_izolado::{Sbdf, fdt::Analizo};

const VIRTIO_VENDOR: u16 = 0x1af4;
const VIRTIO_BLK_MODERNA: u16 = 0x1042;
const VIRTIO_BLK_TRANSIRA: u16 = 0x1001;

/// Trovu la unuan virtio-blk-funkcion sen ŝanĝi ĝian PCI-agordon.
pub fn raporti(analizo: &Analizo) {
    for ecam in analizo.ecamoj() {
        for buso in ecam.unua_buso..=ecam.lasta_buso {
            for aparato in 0..32u8 {
                let bazo = ecam.bazo
                    + (u64::from(buso - ecam.unua_buso) << 20)
                    + (u64::from(aparato) << 15);
                let vendisto = unsafe { legi_vorton(bazo) };
                if vendisto == 0xffff {
                    continue;
                }
                let nombro_da_funkcioj = if unsafe { legi_bajton(bazo + 0x0e) } & 0x80 != 0 {
                    8
                } else {
                    1
                };
                for funkcio in 0..nombro_da_funkcioj {
                    let funkcia_bazo = bazo + (u64::from(funkcio) << 12);
                    let vendisto = unsafe { legi_vorton(funkcia_bazo) };
                    if vendisto != VIRTIO_VENDOR {
                        continue;
                    }
                    let aparato_id = unsafe { legi_vorton(funkcia_bazo + 2) };
                    if !matches!(aparato_id, VIRTIO_BLK_MODERNA | VIRTIO_BLK_TRANSIRA) {
                        continue;
                    }
                    let sbdf = Sbdf::nova(ecam.segmento, buso, aparato, funkcio)
                        .expect("ECAM-kampoj validaj");
                    let rid = sbdf.valoro();
                    let mapo = analizo.mapoj().iter().find(|mapo| {
                        rid >= mapo.requester_id
                            && rid < mapo.requester_id.saturating_add(mapo.nombro)
                    });
                    match mapo {
                        Some(m) => crate::skribu!(
                            "[aparato] virtio-blk SBDF {:04x}:{:02x}:{:02x}.{:x}; RID 0x{:x}, SID 0x{:x} per FDT\n",
                            sbdf.segmento(),
                            sbdf.buso(),
                            sbdf.aparato(),
                            sbdf.funkcio(),
                            rid,
                            m.stream_id + (rid - m.requester_id)
                        ),
                        None => crate::skribu!(
                            "[aparato] virtio-blk SBDF {:04x}:{:02x}:{:02x}.{:x}; FDT iommu-map mankas por RID 0x{:x}\n",
                            sbdf.segmento(),
                            sbdf.buso(),
                            sbdf.aparato(),
                            sbdf.funkcio(),
                            rid
                        ),
                    }
                    return;
                }
            }
        }
    }
    crate::skribu!("[aparato] PCIe virtio-blk ne trovita en la validigitaj ECAM-regionoj\n");
}

/// Legu la PCI-vorton ĉe 16-bajte aliniigita ECAM-adreso.
///
/// # Sekureco
/// `adreso` devas esti en ECAM-regiono validigita el FDT kaj mapita kiel
/// `Device-nGnRnE` antaŭ la alvoko.
unsafe fn legi_vorton(adreso: u64) -> u16 {
    unsafe { read_volatile(adreso as *const u16) }
}

/// Legu PCI-bajton el validigita ECAM-regiono.
///
/// # Sekureco
/// `adreso` devas esti en ECAM-regiono validigita el FDT kaj mapita kiel
/// `Device-nGnRnE` antaŭ la alvoko.
unsafe fn legi_bajton(adreso: u64) -> u8 {
    unsafe { read_volatile(adreso as *const u8) }
}
