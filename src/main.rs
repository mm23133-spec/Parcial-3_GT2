// ======================================================
// Parcial - Árbol AVL en Rust
// Sistema de gestión de libros
// ======================================================

#[derive(Debug, Clone)]
struct Libro {
    isbn: u32,
    titulo: String,
}

struct Nodo {
    libro: Libro,
    izquierdo: Option<Box<Nodo>>,
    derecho: Option<Box<Nodo>>,
    altura: i32,
}

impl Nodo {
    fn nuevo(libro: Libro) -> Self {
        Nodo {
            libro,
            izquierdo: None,
            derecho: None,
            altura: 1,
        }
    }
}

// ------------------------------------------------------
// FUNCIONES AUXILIARES
// ------------------------------------------------------

fn obtener_altura(nodo: &Option<Box<Nodo>>) -> i32 {
    nodo.as_ref().map_or(0, |n| n.altura)
}

fn actualizar_altura(nodo: &mut Nodo) {
    nodo.altura = 1 + std::cmp::max(
        obtener_altura(&nodo.izquierdo),
        obtener_altura(&nodo.derecho),
    );
}

fn obtener_balance(nodo: &Nodo) -> i32 {
    obtener_altura(&nodo.izquierdo)
        - obtener_altura(&nodo.derecho)
}

// ------------------------------------------------------
// ROTACIONES
// ------------------------------------------------------

fn rotar_derecha(mut y: Box<Nodo>) -> Box<Nodo> {

    // take() extrae el nodo y deja None en su lugar
    let mut x = y.izquierdo.take().unwrap();

    y.izquierdo = x.derecho.take();

    actualizar_altura(&mut y);

    x.derecho = Some(y);

    actualizar_altura(&mut x);

    x
}

fn rotar_izquierda(mut x: Box<Nodo>) -> Box<Nodo> {

    let mut y = x.derecho.take().unwrap();

    x.derecho = y.izquierdo.take();

    actualizar_altura(&mut x);

    y.izquierdo = Some(x);

    actualizar_altura(&mut y);

    y
}

// ------------------------------------------------------
// BALANCEO AVL
// ------------------------------------------------------

fn balancear(
    mut nodo: Box<Nodo>,
    isbn_ref: u32,
) -> Box<Nodo> {

    let balance = obtener_balance(&nodo);

    // izquierda - izquierda
    if balance > 1
        && isbn_ref < nodo.izquierdo.as_ref().unwrap().libro.isbn
    {
        return rotar_derecha(nodo);
    }

    // derecha - derecha
    if balance < -1
        && isbn_ref > nodo.derecho.as_ref().unwrap().libro.isbn
    {
        return rotar_izquierda(nodo);
    }

    // izquierda - derecha
    if balance > 1
        && isbn_ref > nodo.izquierdo.as_ref().unwrap().libro.isbn
    {
        let hijo_izq = nodo.izquierdo.take().unwrap();

        nodo.izquierdo = Some(rotar_izquierda(hijo_izq));

        return rotar_derecha(nodo);
    }

    // derecha - izquierda
    if balance < -1
        && isbn_ref < nodo.derecho.as_ref().unwrap().libro.isbn
    {
        let hijo_der = nodo.derecho.take().unwrap();

        nodo.derecho = Some(rotar_derecha(hijo_der));

        return rotar_izquierda(nodo);
    }

    nodo
}

// ------------------------------------------------------
// INSERTAR
// ------------------------------------------------------

fn insertar(
    nodo_opt: Option<Box<Nodo>>,
    libro: Libro,
) -> Box<Nodo> {

    let mut nodo = match nodo_opt {
        None => return Box::new(Nodo::nuevo(libro)),
        Some(n) => n,
    };

    let nuevo_isbn = libro.isbn;

    if nuevo_isbn < nodo.libro.isbn {

        nodo.izquierdo =
            Some(insertar(nodo.izquierdo.take(), libro));

    } else if nuevo_isbn > nodo.libro.isbn {

        nodo.derecho =
            Some(insertar(nodo.derecho.take(), libro));

    } else {

        return nodo;
    }

    actualizar_altura(&mut nodo);

    balancear(nodo, nuevo_isbn)
}

// ------------------------------------------------------
// BÚSQUEDA
// ------------------------------------------------------

fn buscar<'a>(
    nodo: &'a Option<Box<Nodo>>,
    isbn: u32,
) -> Option<&'a Libro> {

    match nodo {

        None => None,

        Some(n) => {

            if isbn == n.libro.isbn {

                Some(&n.libro)

            } else if isbn < n.libro.isbn {

                buscar(&n.izquierdo, isbn)

            } else {

                buscar(&n.derecho, isbn)
            }
        }
    }
}

// ------------------------------------------------------
// EXTRAER EL MENOR
// ------------------------------------------------------

fn extraer_minimo(
    mut nodo: Box<Nodo>,
) -> (Box<Nodo>, Option<Box<Nodo>>) {

    if nodo.izquierdo.is_none() {

        let derecho = nodo.derecho.take();

        (nodo, derecho)

    } else {

        let (minimo, nuevo_izq) =
            extraer_minimo(nodo.izquierdo.take().unwrap());

        nodo.izquierdo = nuevo_izq;

        actualizar_altura(&mut nodo);

        let referencia = minimo.libro.isbn;

        (minimo, Some(balancear(nodo, referencia)))
    }
}

// ------------------------------------------------------
// ELIMINAR
// ------------------------------------------------------

fn eliminar(
    nodo_opt: Option<Box<Nodo>>,
    isbn: u32,
) -> Option<Box<Nodo>> {

    let mut nodo = match nodo_opt {
        None => return None,
        Some(n) => n,
    };

    if isbn < nodo.libro.isbn {

        nodo.izquierdo =
            eliminar(nodo.izquierdo.take(), isbn);

    } else if isbn > nodo.libro.isbn {

        nodo.derecho =
            eliminar(nodo.derecho.take(), isbn);

    } else {

        // nodo hoja
        if nodo.izquierdo.is_none()
            && nodo.derecho.is_none()
        {
            return None;
        }

        // un hijo derecho
        if nodo.izquierdo.is_none() {
            return nodo.derecho.take();
        }

        // un hijo izquierdo
        if nodo.derecho.is_none() {
            return nodo.izquierdo.take();
        }

        // dos hijos
        let (sucesor, nuevo_der) =
            extraer_minimo(nodo.derecho.take().unwrap());

        let isbn_ref = sucesor.libro.isbn;

        nodo.libro = sucesor.libro;

        nodo.derecho = nuevo_der;

        actualizar_altura(&mut nodo);

        return Some(balancear(nodo, isbn_ref));
    }

    actualizar_altura(&mut nodo);

    let referencia = nodo.libro.isbn;

    Some(balancear(nodo, referencia))
}

// ------------------------------------------------------
// ESTADÍSTICAS
// ------------------------------------------------------

struct Estadisticas {
    altura_total: i32,
    total_nodos: u32,
    isbn_mayor: Option<Libro>,
}

fn calcular_estadisticas(
    nodo: &Option<Box<Nodo>>,
) -> Estadisticas {

    match nodo {

        None => Estadisticas {
            altura_total: 0,
            total_nodos: 0,
            isbn_mayor: None,
        },

        Some(n) => {

            let izq = calcular_estadisticas(&n.izquierdo);
            let der = calcular_estadisticas(&n.derecho);

            let mayor = if der.isbn_mayor.is_some() {
                der.isbn_mayor
            } else {
                Some(n.libro.clone())
            };

            Estadisticas {
                altura_total: n.altura,
                total_nodos: 1 + izq.total_nodos + der.total_nodos,
                isbn_mayor: mayor,
            }
        }
    }
}

// ------------------------------------------------------
// IMPRIMIR ÁRBOL
// ------------------------------------------------------

fn imprimir(nodo: &Option<Box<Nodo>>, nivel: usize) {

    if let Some(n) = nodo {

        imprimir(&n.derecho, nivel + 1);

        println!(
            "{:indent$}[ISBN: {}] {}",
            "",
            n.libro.isbn,
            n.libro.titulo,
            indent = nivel * 4
        );

        imprimir(&n.izquierdo, nivel + 1);
    }
}

// ------------------------------------------------------
// MAIN
// ------------------------------------------------------

fn main() {

    println!("======================================");
    println!("   SISTEMA AVL DE BIBLIOTECA");
    println!("======================================\n");

    let mut raiz: Option<Box<Nodo>> = None;

    let datos = vec![
        (10, "El Quijote"),
        (20, "1984"),
        (30, "Hamlet"),
        (5, "Fahrenheit 451"),
        (2, "La Odisea"),
        (25, "El Principito"),
    ];

    println!("Insertando libros...\n");

    for (isbn, titulo) in datos {

        let libro = Libro {
            isbn,
            titulo: titulo.to_string(),
        };

        raiz = Some(insertar(raiz.take(), libro));
    }

    println!("ÁRBOL AVL:\n");

    imprimir(&raiz, 0);

    // --------------------------------------------------
    // PRUEBAS DE BÚSQUEDA
    // --------------------------------------------------

    println!("\n========== BÚSQUEDA ==========");

    match buscar(&raiz, 25) {

        Some(libro) => {
            println!(
                "Libro encontrado: {} - {}",
                libro.isbn,
                libro.titulo
            );
        }

        None => println!("No encontrado"),
    }

    match buscar(&raiz, 99) {

        Some(_) => println!("ISBN encontrado"),

        None => println!("ISBN 99 no existe"),
    }

    // --------------------------------------------------
    // PRUEBAS DE ELIMINACIÓN
    // --------------------------------------------------

    println!("\n========== ELIMINAR ==========");

    raiz = eliminar(raiz.take(), 2);

    println!("\nDespués de eliminar ISBN 2:\n");

    imprimir(&raiz, 0);

    raiz = eliminar(raiz.take(), 20);

    println!("\nDespués de eliminar ISBN 20:\n");

    imprimir(&raiz, 0);

    // --------------------------------------------------
    // ESTADÍSTICAS
    // --------------------------------------------------

    println!("\n======= ESTADÍSTICAS =======");

    let datos = calcular_estadisticas(&raiz);

    println!("Altura del árbol: {}", datos.altura_total);

    println!("Cantidad de nodos: {}", datos.total_nodos);

    match datos.isbn_mayor {

        Some(libro) => {
            println!(
                "ISBN más alto: {} - {}",
                libro.isbn,
                libro.titulo
            );
        }

        None => println!("Árbol vacío"),
    }
}
