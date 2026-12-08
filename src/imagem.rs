//! Fotos entram em qualquer tamanho e saem em WebP, já giradas pelo EXIF.

use std::io::Cursor;

use image::imageops::FilterType;
use image::{DynamicImage, ImageDecoder, ImageReader, Limits};
use laravel::http::UploadedFile;
use laravel::storage;

#[derive(Clone, Copy)]
pub enum Formato {
    /// Quadrada, para o retrato redondo de uma pessoa.
    Retrato,
    /// Larga, para a foto da família.
    Capa,
}

/// Converte e grava no disco público. Devolve o caminho, ou `None` se o arquivo não for uma foto legível.
pub async fn guardar(arquivo: &UploadedFile, formato: Formato) -> laravel::Result<Option<String>> {
    let bytes = tokio::fs::read(arquivo.path()).await?;

    let Some(webp) = tokio::task::spawn_blocking(move || converter(&bytes, formato)).await? else {
        return Ok(None);
    };

    let caminho = format!("fotos/{}.webp", laravel::str::random(32));
    storage::disk("public")?.put(&caminho, webp).await?;

    Ok(Some(caminho))
}

pub async fn apagar(caminho: Option<&str>) -> laravel::Result<()> {
    if let Some(caminho) = caminho {
        storage::disk("public")?.delete(caminho).await?;
    }

    Ok(())
}

fn converter(bytes: &[u8], formato: Formato) -> Option<Vec<u8>> {
    let mut leitor = ImageReader::new(Cursor::new(bytes)).with_guessed_format().ok()?;
    let mut limites = Limits::default();
    // A phone photo decodes to ~50 MB; the server has little memory to spare...
    limites.max_alloc = Some(200 * 1024 * 1024);
    leitor.limits(limites);

    let mut decodificador = leitor.into_decoder().ok()?;
    let orientacao = decodificador.orientation().ok()?;
    let mut foto = DynamicImage::from_decoder(decodificador).ok()?;
    foto.apply_orientation(orientacao);

    let foto = match formato {
        Formato::Retrato => foto.resize_to_fill(512, 512, FilterType::Lanczos3),
        Formato::Capa => foto.resize(1280, 1280, FilterType::Lanczos3),
    };

    let rgb = DynamicImage::ImageRgb8(foto.to_rgb8());
    let webp = webp::Encoder::from_image(&rgb).ok()?.encode(82.0);

    Some(webp.to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn png(largura: u32, altura: u32) -> Vec<u8> {
        let mut saida = Cursor::new(Vec::new());
        DynamicImage::new_rgb8(largura, altura)
            .write_to(&mut saida, image::ImageFormat::Png)
            .unwrap();
        saida.into_inner()
    }

    #[test]
    fn retrato_sai_quadrado_em_webp() {
        let webp = converter(&png(900, 600), Formato::Retrato).unwrap();

        assert_eq!(&webp[8..12], b"WEBP");
        let foto = image::load_from_memory(&webp).unwrap();
        assert_eq!((foto.width(), foto.height()), (512, 512));
    }

    #[test]
    fn arquivo_que_nao_e_foto_e_recusado() {
        assert!(converter(b"isto nao e uma foto", Formato::Capa).is_none());
    }
}
