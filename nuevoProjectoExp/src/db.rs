use anyhow::Result;
use rusqlite::{params, Connection};
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq)]
pub struct Producto {
    pub id: i64,
    pub codigo: String,
    pub nombre: String,
    pub categoria: String,
    pub precio: f64,
    pub stock: i32,
    pub stock_minimo: i32,
    pub ubicacion: String,
}

impl Producto {
    pub fn es_faltante(&self) -> bool {
        self.stock <= self.stock_minimo
    }

    pub fn sin_stock(&self) -> bool {
        self.stock <= 0
    }

    pub fn cantidad_a_reponer(&self) -> i32 {
        let objetivo = (self.stock_minimo * 2).max(self.stock_minimo + 1);
        (objetivo - self.stock).max(1)
    }
}

pub struct Database {
    conn: Connection,
}

impl Database {
    pub fn new(db_path: PathBuf) -> Result<Self> {
        let conn = Connection::open(db_path)?;
        let db = Self { conn };
        db.init_schema()?;
        db.seed_if_empty()?;
        Ok(db)
    }

    fn init_schema(&self) -> Result<()> {
        self.conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS productos (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                codigo TEXT NOT NULL UNIQUE,
                nombre TEXT NOT NULL,
                categoria TEXT NOT NULL,
                precio REAL NOT NULL DEFAULT 0.0,
                stock INTEGER NOT NULL DEFAULT 0,
                stock_minimo INTEGER NOT NULL DEFAULT 1,
                ubicacion TEXT NOT NULL DEFAULT ''
            );",
        )?;
        Ok(())
    }

    fn seed_if_empty(&self) -> Result<()> {
        let count: i64 = self
            .conn
            .query_row("SELECT COUNT(*) FROM productos", [], |row| row.get(0))?;

        if count == 0 {
            let iniciales = vec![
                ("HER-001", "Disco de Corte 115mm x 1.0mm Inox", "Insumos", 1850.0, 4, 15, "Estante A-1"),
                ("HER-002", "Amoladora Angular 850W 4 1/2\"", "Herramientas", 84500.0, 3, 2, "Vitrina 1"),
                ("TOR-010", "Tornillo Autoperforante T2 Aguja x100u", "Tornillería", 3200.0, 2, 10, "Gaveta T-04"),
                ("TOR-011", "Bulón Hexagonal M10 x 50mm Zincado", "Tornillería", 450.0, 45, 20, "Gaveta T-12"),
                ("LUB-005", "Aceite Sintético 5W-30 Bidón 4L", "Lubricantes", 48900.0, 1, 5, "Estante C-2"),
                ("LUB-006", "Lubricante Multiuso Aerosol WD-40 250ml", "Lubricantes", 9800.0, 0, 6, "Estante C-1"),
                ("ELE-020", "Cinta Aisladora PVC Negra 20m Ignífuga", "Electricidad", 2100.0, 18, 10, "Estante B-4"),
                ("ELE-021", "Cable Unipolar 2.5mm² Rollo x 100m Rojo", "Electricidad", 54000.0, 1, 3, "Estante B-1"),
                ("REP-101", "Filtro de Aceite Universal M20x1.5", "Repuestos", 11200.0, 0, 4, "Estante D-3"),
                ("REP-102", "Juego Pastillas de Freno Delanteras", "Repuestos", 34600.0, 6, 4, "Estante D-5"),
                ("INS-030", "Electrodo 6013 2.5mm Caja x 5kg", "Insumos", 27500.0, 2, 5, "Estante A-3"),
                ("HER-015", "Juego Llaves Combinadas 8 a 24mm Cr-V", "Herramientas", 62000.0, 4, 2, "Tablero P-2"),
            ];

            for (codigo, nombre, categoria, precio, stock, stock_minimo, ubicacion) in iniciales {
                self.conn.execute(
                    "INSERT INTO productos (codigo, nombre, categoria, precio, stock, stock_minimo, ubicacion)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                    params![codigo, nombre, categoria, precio, stock, stock_minimo, ubicacion],
                )?;
            }
        }
        Ok(())
    }

    pub fn listar_productos(&self) -> Result<Vec<Producto>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, codigo, nombre, categoria, precio, stock, stock_minimo, ubicacion
             FROM productos
             ORDER BY categoria ASC, nombre ASC",
        )?;

        let rows = stmt.query_map([], |row| {
            Ok(Producto {
                id: row.get(0)?,
                codigo: row.get(1)?,
                nombre: row.get(2)?,
                categoria: row.get(3)?,
                precio: row.get(4)?,
                stock: row.get(5)?,
                stock_minimo: row.get(6)?,
                ubicacion: row.get(7)?,
            })
        })?;

        let mut list = Vec::new();
        for r in rows {
            list.push(r?);
        }
        Ok(list)
    }

    pub fn guardar_producto(
        &self,
        id: Option<i64>,
        codigo: &str,
        nombre: &str,
        categoria: &str,
        precio: f64,
        stock: i32,
        stock_minimo: i32,
        ubicacion: &str,
    ) -> Result<()> {
        if let Some(prod_id) = id {
            self.conn.execute(
                "UPDATE productos
                 SET codigo = ?1, nombre = ?2, categoria = ?3, precio = ?4, stock = ?5, stock_minimo = ?6, ubicacion = ?7
                 WHERE id = ?8",
                params![codigo, nombre, categoria, precio, stock, stock_minimo, ubicacion, prod_id],
            )?;
        } else {
            self.conn.execute(
                "INSERT INTO productos (codigo, nombre, categoria, precio, stock, stock_minimo, ubicacion)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![codigo, nombre, categoria, precio, stock, stock_minimo, ubicacion],
            )?;
        }
        Ok(())
    }

    pub fn ajustar_stock(&self, id: i64, delta: i32) -> Result<()> {
        self.conn.execute(
            "UPDATE productos SET stock = MAX(0, stock + ?1) WHERE id = ?2",
            params![delta, id],
        )?;
        Ok(())
    }

    pub fn eliminar_producto(&self, id: i64) -> Result<()> {
        self.conn
            .execute("DELETE FROM productos WHERE id = ?1", params![id])?;
        Ok(())
    }
}
