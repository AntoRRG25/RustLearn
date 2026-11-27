use crate::db::Producto;
use anyhow::Result;
use chrono::Local;
use printpdf::*;
use std::fs::File;
use std::io::BufWriter;
use std::path::PathBuf;

pub fn generar_pdf_faltantes(productos: &[Producto], output_path: PathBuf) -> Result<PathBuf> {
    let faltantes: Vec<&Producto> = productos.iter().filter(|p| p.es_faltante()).collect();

    let (doc, page1, layer1) = PdfDocument::new(
        "Reporte de Faltantes - Inventario de Taller",
        Mm(210.0),
        Mm(297.0),
        "Capa 1",
    );

    let font_bold = doc.add_builtin_font(BuiltinFont::HelveticaBold)?;
    let font_regular = doc.add_builtin_font(BuiltinFont::Helvetica)?;

    let mut current_page = page1;
    let mut current_layer = layer1;
    let mut y_mm = 275.0_f32;

    let fecha_actual = Local::now().format("%d/%m/%Y %H:%M").to_string();

    let escribir_encabezado = |layer: &PdfLayerReference, y: &mut f32| {
        layer.use_text(
            "REPORTE DE FALTANTES / ORDEN DE REPOSICION - TALLER",
            14.0,
            Mm(15.0),
            Mm(*y),
            &font_bold,
        );
        *y -= 6.5;
        layer.use_text(
            format!(
                "Fecha de emision: {}   |   Articulos a reponer: {}",
                fecha_actual,
                faltantes.len()
            ),
            9.5,
            Mm(15.0),
            Mm(*y),
            &font_regular,
        );
        *y -= 6.0;

        // Línea divisoria superior
        let points = vec![
            (Point::new(Mm(15.0), Mm(*y)), false),
            (Point::new(Mm(195.0), Mm(*y)), false),
        ];
        let line = Line {
            points,
            is_closed: false,
        };
        layer.set_outline_thickness(1.0);
        layer.add_line(line);

        *y -= 5.5;
        // Encabezados de columnas
        layer.use_text("CODIGO", 8.5, Mm(15.0), Mm(*y), &font_bold);
        layer.use_text("PRODUCTO / DESCRIPCION", 8.5, Mm(38.0), Mm(*y), &font_bold);
        layer.use_text("CATEGORIA", 8.5, Mm(108.0), Mm(*y), &font_bold);
        layer.use_text("UBIC.", 8.5, Mm(135.0), Mm(*y), &font_bold);
        layer.use_text("ACTUAL", 8.5, Mm(154.0), Mm(*y), &font_bold);
        layer.use_text("MIN.", 8.5, Mm(170.0), Mm(*y), &font_bold);
        layer.use_text("PEDIR", 8.5, Mm(182.0), Mm(*y), &font_bold);

        *y -= 3.0;
        let points2 = vec![
            (Point::new(Mm(15.0), Mm(*y)), false),
            (Point::new(Mm(195.0), Mm(*y)), false),
        ];
        layer.set_outline_thickness(0.5);
        layer.add_line(Line {
            points: points2,
            is_closed: false,
        });
        *y -= 6.0;
    };

    let layer_ref = doc.get_page(current_page).get_layer(current_layer);
    escribir_encabezado(&layer_ref, &mut y_mm);

    let mut costo_estimado_reposicion = 0.0_f64;

    for prod in &faltantes {
        if y_mm < 25.0 {
            let (new_page, new_layer) = doc.add_page(Mm(210.0), Mm(297.0), "Pagina Siguiente");
            current_page = new_page;
            current_layer = new_layer;
            y_mm = 275.0;
            let l_ref = doc.get_page(current_page).get_layer(current_layer);
            escribir_encabezado(&l_ref, &mut y_mm);
        }

        let layer = doc.get_page(current_page).get_layer(current_layer);
        let a_pedir = prod.cantidad_a_reponer();
        costo_estimado_reposicion += (a_pedir as f64) * prod.precio;

        let nombre_recortado: String = prod.nombre.chars().take(35).collect();
        let cat_recortada: String = prod.categoria.chars().take(13).collect();
        let ubic_recortada: String = prod.ubicacion.chars().take(10).collect();

        layer.use_text(&prod.codigo, 8.5, Mm(15.0), Mm(y_mm), &font_bold);
        layer.use_text(nombre_recortado, 8.5, Mm(38.0), Mm(y_mm), &font_regular);
        layer.use_text(cat_recortada, 8.5, Mm(108.0), Mm(y_mm), &font_regular);
        layer.use_text(ubic_recortada, 8.5, Mm(135.0), Mm(y_mm), &font_regular);
        layer.use_text(
            format!("{}", prod.stock),
            8.5,
            Mm(157.0),
            Mm(y_mm),
            &font_bold,
        );
        layer.use_text(
            format!("{}", prod.stock_minimo),
            8.5,
            Mm(172.0),
            Mm(y_mm),
            &font_regular,
        );
        layer.use_text(
            format!("+{}", a_pedir),
            8.5,
            Mm(184.0),
            Mm(y_mm),
            &font_bold,
        );

        y_mm -= 6.5;
    }

    let layer = doc.get_page(current_page).get_layer(current_layer);
    y_mm -= 2.0;
    layer.set_outline_thickness(0.8);
    layer.add_line(Line {
        points: vec![
            (Point::new(Mm(15.0), Mm(y_mm)), false),
            (Point::new(Mm(195.0), Mm(y_mm)), false),
        ],
        is_closed: false,
    });
    y_mm -= 7.0;
    layer.use_text(
        format!(
            "Costo estimado total de reposicion sugerida: $ {:.2}",
            costo_estimado_reposicion
        ),
        10.0,
        Mm(15.0),
        Mm(y_mm),
        &font_bold,
    );

    doc.save(&mut BufWriter::new(File::create(&output_path)?))?;
    Ok(output_path)
}
