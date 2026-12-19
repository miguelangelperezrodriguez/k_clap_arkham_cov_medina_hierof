use std::{any::Any, fs};
use clap::{Args, Parser, Subcommand};
use serde::Deserialize;
use std::io::{self, BufRead, BufReader, Write};
use std::fs::OpenOptions;
use std::fs::File;
use rand::Rng;
use std::fs::Permissions;
use std::os::unix::fs::PermissionsExt;
use std::string::String;
use std::error::Error;

const FICHERO_CSV : &str = "personajes.csv";
const FICHERO_CSV_BACK : &str = "personajes_back.csv";
const FICHERO_COVENANT : &str = "personajes_covenant.csv";

#[derive(Debug,PartialEq)]
enum Bando {
    Rojo,
    Azul,
    Verde,
    Amarillo,
    Violeta
}

#[derive(Debug)]
struct PersonajeCovenant (Bando,String,u8);

impl PersonajeCovenant {
    fn nuevo (bando_personaje : Bando, _descr_personaje : String, nivel_personaje : u8 ) {
        PersonajeCovenant(bando_personaje,_descr_personaje,nivel_personaje);
    }
}

fn convertir_bando_str (bando :&str) -> Bando {
    let bando_tipado = match bando.trim() {
        "Rojo" => Bando::Rojo,
        "Azul" => Bando::Azul,
        "Verde" => Bando::Verde,
        "Amarillo" => Bando::Amarillo,
        "Violeta" => Bando::Violeta,
        _ => Bando::Rojo
    };
    bando_tipado
}

fn indices_pacto (personajes_covenant : &[PersonajeCovenant]) -> (usize, usize, usize) {

    // Iniciamos aleatorios
    let mut rng = rand::rng();

    // Primer elemento aleatorio
    let i1 : usize = rng.random_range(0..personajes_covenant.len());
    let i1e = i1.clone();

    let misma_familia = loop {
        let i2 : usize = rng.random_range(0..personajes_covenant.len());
        let bando1 = &personajes_covenant[i1e].0;
        let bando2 = &personajes_covenant[i2].0;
        if bando1==bando2 {
            break i2;
        } 
    };
        
    let distinta_familia = loop {
        let i3 : usize = rng.random_range(0..personajes_covenant.len());
        let bando1 = &personajes_covenant[i1e].0;
        let bando2 = &personajes_covenant[i3].0;
        if bando1!=bando2 {
            break i3;
        } 
    };    
        
    // Devolvemos los indices
    (i1,misma_familia,distinta_familia)
}

fn iniciar_personajes_covenant (personajes_covenant: &mut Vec<PersonajeCovenant>) -> Result<String,Box<dyn Error>> {

    let archivo = File::open(FICHERO_COVENANT)?;
    let lector = BufReader::new(archivo);    


    // Borramos datos anteriores si los hubiera
    personajes_covenant.clear();

    // Lectura del CSV
    for (i, linea) in lector.lines().enumerate() {
        let linea = linea?;
        let linea = linea.trim();

        // Saltar líneas vacías o la cabecera
        if i == 0 || linea.is_empty() {
            continue;
        }

        let campos: Vec<&str> = linea.split(',').map(str::trim).collect();
        if campos.len() < 3 {
            return Err(format!("Línea {} con formato inválido: {}", i + 1, linea).into());
        }

        let descripcion = campos[0].to_string();
        let bando: String = campos[1].to_string();
        let nivel: u8 = campos[2].parse()?;

        // Convertimos el bando

        let bando_tipado = convertir_bando_str(&bando);


        personajes_covenant.push(PersonajeCovenant (bando_tipado, descripcion, nivel ));
    }

    println!("{:?}",personajes_covenant);
    println!("Nro de elementos : {}",personajes_covenant.len());


    Ok(String::from("OK"))
}

// LIBRO DEL HIEROFANTE
pub trait Cyclable {

    // Sería el --hasta de Arkham Horror, para detener el ciclo de cruces.

    //fn next(&mut self);
    
}

pub trait Reflect: Any {
    /// Devuelve el nombre del tipo (ej. "mi_crate::Usuario")
    fn type_name(&self) -> &'static str {
        std::any::type_name::<Self>()
    }

    /// Devuelve una lista con los nombres de los campos
    fn field_names(&self) -> &'static [&'static str];

    /// Obtiene una referencia inmutable a un campo por su nombre
    fn field(&self, name: &str) -> Option<&dyn Any>;

    /// Obtiene una referencia mutable a un campo por su nombre
    fn field_mut(&mut self, name: &str) -> Option<&mut dyn Any>;
}

#[derive(Parser, Debug)]
#[command(name = "juegos", version, about = "CLI para gestionar partidas y datos")]
struct Cli {
    #[command(subcommand)]
    comando: Comando,
}

// VELA IZDA, VELA DERECHA, CORONA.

#[derive(Subcommand, Debug)]
enum Comando {
    /// Comandos relacionados con Arkham Horror
    #[command(name = "arkham-horror", alias = "ah")]
    ArkhamHorror(ArkhamArgs),

    /// Comandos relacionados con Covenant
    #[command(name = "covenant", alias = "cov")]
    Covenant(CovenantArgs),
}

// ESTRUCTURAS : VENTANALES

#[derive(Args, Debug)]
struct ArkhamArgs {
    #[command(subcommand)]
    accion: ArkhamAccion,
}

fn obtener_mayor_locura(personajes: &[Personaje]) -> Option<&Personaje> {
    personajes
        .iter()
        .filter_map(|personaje| match personaje {
            Personaje { locura, .. } => Some((personaje, *locura)),
        })
        .max_by_key(|&(_, locura)| locura)
        .map(|(personaje, _)| personaje)
}

fn obtener_menor_locura(personajes: &[Personaje]) -> Option<&Personaje> {
    personajes
        .iter()
        .filter_map(|personaje| match personaje {
            Personaje { locura, .. } => Some((personaje, *locura)),
        })
        .min_by_key(|&(_, locura)| locura)
        .map(|(personaje, _)| personaje)
}

fn obtener_cercano_locura(personajes : &[Personaje],cercano:u8) -> Option<&Personaje>{
    personajes
    .iter()
    .min_by_key (|p| 
         p.locura.abs_diff(cercano))
}

#[derive(Debug,Deserialize)]
struct Personaje {
    nombre: String,
    nivel: u8,
    positivo: u8,
    locura: u8,
}

fn leer_csv_arkham() -> Result<Vec<Personaje>, Box<dyn Error>> {
    let mut rdr = csv::ReaderBuilder::new().has_headers(false).from_path(FICHERO_CSV)?;
    let mut registros = Vec::new();

    for resultado in rdr.deserialize() {
        let personaje :  Personaje = resultado?;
        registros.push(personaje);
    }

    Ok(registros)
}

#[derive(Subcommand, Debug,Clone)]
enum ArkhamAccion {
    /// Crea un nuevo personaje --nombre --nivel
    Nueva {
        /// Nombre del personaje
        #[arg(short, long)]
        nombre: String,
        /// Nivel del personaje
        #[arg(long)]
        nivel : u8,
        /// Bando del personaje 1:Positivo 0:Negativo
        #[arg(short,long,default_value_t=1)]
        positivo : u8, 
        /// Nivel de locura
        #[arg(short, long, default_value_t = 0)]    
        locura: u8,
    },
    /// Lista los personajes activos
    Listar,
    /// Cruza personajes entre sí. --nro --hasta
    Cruzar {
        /// Nro. de iteraciones
        #[arg(long, default_value_t = 0)]        
        nro : u8,
        /// Iterar hasta que algún personaje llega a ese nivel de locura
        #[arg(long,default_value_t = 0)]
        hasta : u8,
    },
    /// Restaura el fichero de datos con el original
    Restaurar,
}

#[derive(Args, Debug)]
struct CovenantArgs {
    #[command(subcommand)]
    accion: CovenantAccion,
}

#[derive(Subcommand, Debug)]
enum CovenantAccion {
    /// Da una salida de un pacto test
    Iniciar,
    /// Crea un pacto según estado de personajes --cercano
    Integrar {
        /// Pactar en el nivel indicado
        #[arg(long, default_value_t = 100)]        
        cercano : u8,
    }
}

// Añade una línea al final de un archivo CSV, creando el archivo si no existe.
fn anadir_linea_csv(ruta: &str, linea: String) -> io::Result<()> {
    // Abre el archivo en modo escritura y añadir al final (lo crea si no existe)
    let mut archivo = OpenOptions::new()
        .append(true)
        .create(true)
        .open(ruta)?;

    // writeln! añade automáticamente un salto de línea (\n) al final del String
    writeln!(archivo, "{}", linea)?;

    Ok(())
}

fn main() {
    let cli = Cli::parse();

    let mut personajes: Vec<ArkhamAccion> = Vec::new();
    let mut nropersonajes: u8 = 0;


    let mut personajes_covenant : Vec<PersonajeCovenant> = Vec::new();   
    let _ = iniciar_personajes_covenant (&mut personajes_covenant);


    match cli.comando {
        Comando::ArkhamHorror(args) => match args.accion {
            ArkhamAccion::Nueva { nombre, nivel, positivo,locura} => {
        
                println!("Arkham Horror -> Personaje '{nombre}'  (Nivel : {nivel} )");
                
                let linea = format!("{},{},{},{}",nombre , nivel,
                positivo,locura);

                // Añadir linea al fichero CSCV
                anadir_linea_csv(FICHERO_CSV, linea).expect("No se pudo añadir la línea al archivo CSV");

            }
            ArkhamAccion::Listar => {
                println!("Arkham Horror -> listando personajes...");

                // Lee todo el contenido del archivo a un String
                let contenido = fs::read_to_string(FICHERO_CSV).expect("No se pudo leer el archivo CSV");

                // Itera sobre cada línea y la imprime en consola
                for linea in contenido.lines() {
                    println!("{}", linea);
                }               

            }
            ArkhamAccion::Restaurar => {
                fs::copy(FICHERO_CSV_BACK, FICHERO_CSV)
                 .expect("Error al sobrescribir el archivo de destino"); 

                 // Ponemos los permisos 660
                let permisos = Permissions::from_mode(0o660);
                fs::set_permissions(FICHERO_CSV, permisos).expect("Error al cambiar permisos al fichero");

                println!("Fichero personajes restaurado correctamente.");  
            }
            ArkhamAccion::Cruzar { nro, hasta } => {
                // Cargar datos.
                // 1. Abrimos el archivo
                let archivo = File::open(FICHERO_CSV).expect("No se pudo abrir el archivo CSV");
                let lector = BufReader::new(archivo);                


                // 2. Iteramos línea a línea (usa .skip(1) si quieres saltar la cabecera)
                for linea_res in lector.lines() {
                    let linea = linea_res.expect("No se pudo leer la línea del archivo CSV");

                    // 3. Separamos por comas, limpiamos espacios y convertimos a Vec<String>
                    let fila: Vec<String> = linea
                        .split(',')
                        .map(|campo| campo.trim().to_string())
                        .collect();

                    let pers = ArkhamAccion::Nueva {
                        nombre: fila[0].clone(),
                        nivel: fila[1].parse::<u8>().unwrap_or(0),
                        positivo: fila[2].parse::<u8>().unwrap_or(0),
                        locura: fila[3].parse::<u8>().unwrap_or(0)
                    };
                    personajes.push(pers);
                    nropersonajes += 1;

                }   

                // CICLICO
                if nro > 0 && nropersonajes>0{
                    let mut rng = rand::rng();
                    // Se cruzan n veces
                    for _i  in 0..nro {
                        let i1 :usize = rng.random_range(0..nropersonajes).into();
                        let i2: usize = rng.random_range(0..nropersonajes).into();
                        // Si se encuentran el mismo la locura aumenta +5
                        if i1 == i2 {
                            if let ArkhamAccion::Nueva { nombre, nivel:_, positivo:_, locura } = &mut personajes[i1] {
                                if *locura<(255-5) {
                                    *locura += 5;
                                    println!("Cruce entre el mismo personaje '{nombre}' -> Locura aumentada a {locura}");
                                }
                            }
                        }
                        // Verificamos 
                        else {
                            let mut bando1: u8 = 0;
                            let mut bando2 :u8 = 0;
                            let mut nivel1 : u8 = 0;
                            let mut nivel2 : u8 = 0;
                            if let ArkhamAccion::Nueva { nombre : _, nivel, positivo, locura: _ } = &mut personajes[i1] {
                                bando1 = *positivo;
                                nivel1 = *nivel;
                            }     
                            if let ArkhamAccion::Nueva { nombre : _, nivel, positivo, locura:_ } = &mut personajes[i2] {
                                bando2 = *positivo;
                                nivel2 = *nivel;
                            } 
                            // Mismo bando
                            if bando1==bando2 {
                                println!("Cruce entre personajes del mismo bando. Curan 1 locura");   
                                // Restauramos 1 punto de locura
                                if let ArkhamAccion::Nueva { nombre: _, nivel: _, positivo:_, locura } = &mut personajes[i1] && *locura>0{
                                        *locura -= 1;
                                } 
                                if let ArkhamAccion::Nueva { nombre:_, nivel:_, positivo:_, locura } = &mut personajes[i2] && *locura>0{
                                        *locura -= 1;
                                }
                            }    
                            // Bandos opuestos
                            else {
                                println!("Cruce entre personajes de bandos opuestos.");
                                // Ponemos locura del nivel cruzado
                                if let ArkhamAccion::Nueva { nombre, nivel:_, positivo:_, locura } = &mut personajes[i1] {
                                        if *locura<(255-nivel2) {                                       
                                            *locura += nivel2; 
                                            println!("Personaje '{nombre}' recibe {nivel2} de locura (total={locura})");   
                                        }
                                } 
                                if let ArkhamAccion::Nueva { nombre, nivel:_, positivo:_, locura } = &mut personajes[i2] {
                                    if *locura<(255-nivel1) { 
                                        *locura += nivel1;
                                        println!("Personaje '{nombre}' recibe {nivel1} de locura (total={locura})");
                                }
                            }
                        }
                    }        
                }
            }

                // CICLICO.
                // Nivel de locura donde para
                if hasta>0 && nropersonajes>0 {

                    let mut rng = rand::rng();
                    loop {

                            let i1 :usize = rng.random_range(0..nropersonajes).into();
                            let i2: usize = rng.random_range(0..nropersonajes).into();
                            // Si se encuentran el mismo la locura aumenta +5
                            if i1 == i2 {
                                if let ArkhamAccion::Nueva { nombre, nivel:_, positivo:_, locura } = &mut personajes[i1] {
                                    if *locura<(255-5) { 
                                       *locura += 5;
                                       println!("Cruce entre el mismo personaje '{nombre}' -> Locura aumentada a {locura}");
                                    }
                                    if *locura>=hasta {
                                        println!("Personaje '{nombre}' ha alcanzado el nivel de locura {hasta}. Deteniendo cruces.");
                                        break;
                                    }
                                }
                            }
                            else {
                                let mut bando1: u8 = 0;
                                let mut bando2 :u8 = 0;
                                let mut nivel1 : u8 = 0;
                                let mut nivel2 : u8 = 0;
                                if let ArkhamAccion::Nueva { nombre:_, nivel, positivo, locura:_ } = &mut personajes[i1] {
                                    bando1 = *positivo;
                                    nivel1 = *nivel;
                                }     
                                if let ArkhamAccion::Nueva { nombre:_, nivel, positivo, locura:_ } = &mut personajes[i2] {
                                    bando2 = *positivo;
                                    nivel2 = *nivel;
                                } 
                                // Mismo bando
                                if bando1==bando2 {
                                    println!("Cruce entre personajes del mismo bando. Curan 1 locura");   
                                    // Restauramos 1 punto de locura
                                    if let ArkhamAccion::Nueva { nombre, nivel:_, positivo:_, locura } = &mut personajes[i1] {
                                        if *locura>0 {
                                            *locura -= 1;
                                        }
                                        if *locura>=hasta {
                                            println!("Personaje '{nombre}' ha alcanzado el nivel de locura {hasta}. Deteniendo cruces.");
                                            break;
                                        }
                                    } 
                                    if let ArkhamAccion::Nueva { nombre, nivel:_, positivo:_, locura } = &mut personajes[i2] {
                                        if *locura>0 {
                                            *locura -= 1;
                                        }
                                        if *locura>=hasta {
                                            println!("Personaje '{nombre}' ha alcanzado el nivel de locura {hasta}. Deteniendo cruces.");
                                            break;
                                        }
                                    }
                                }    
                                // Bandos opuestos
                                else {
                                    println!("Cruce entre personajes de bandos opuestos.");
                                    // Ponemos locura del nivel cruzado
                                    if let ArkhamAccion::Nueva { nombre, nivel:_, positivo:_, locura } = &mut personajes[i1] {
                                            if *locura<(255-nivel2) {
                                                *locura += nivel2; 
                                                println!("Personaje '{nombre}' recibe {nivel2} de locura (total={locura})"); 
                                            }
                                            if *locura>=hasta {
                                                println!("Personaje '{nombre}' ha alcanzado el nivel de locura {hasta}. Deteniendo cruces.");
                                                break;
                                            }
                                    } 
                                    if let ArkhamAccion::Nueva { nombre, nivel:_, positivo:_, locura } = &mut personajes[i2] {
                                            if *locura<(255-nivel1) {
                                                *locura += nivel1;
                                                println!("Personaje '{nombre}' recibe {nivel1} de locura (total={locura})");
                                            }
                                            if *locura>=hasta {
                                                println!("Personaje '{nombre}' ha alcanzado el nivel de locura {hasta}. Deteniendo cruces.");
                                                break;
                                            }
                                    }
                                }
                            }
                            
                        }
            
                }
                
                // Guardamos los cambios en el archivo CSV
                let mut archivo = OpenOptions::new()
                    .write(true)
                    .truncate(true) // Borra el contenido anterior
                    .open(FICHERO_CSV)
                    .expect("No se pudo abrir el archivo CSV para escribir");

                for personaje  in personajes {
                    if let ArkhamAccion::Nueva { nombre, nivel, positivo, locura }
                        = personaje {
                            let linea = format!("{},{},{},{}", nombre, nivel, positivo, locura);
                            println!("{}", linea);
                            writeln!(archivo, "{}", linea).expect("No se pudo escribir en el archivo CSV");
                        }
                    }
            }
        },
        Comando::Covenant(args) => match args.accion {
            CovenantAccion::Iniciar => {
                iniciar_personajes_covenant(&mut personajes_covenant).expect("Error al iniciar personajes.");
                println!("Resolviendo pacto aleatorio.");
                let (_i1,_i2,_i3) =indices_pacto(&personajes_covenant);
                println!("Indices de pacto : {} , {} , {}",_i1,_i2,_i3);
            }
            CovenantAccion::Integrar  { cercano}  => {
                println!("Generando pacto...");

                // Pacto aleatorio
                iniciar_personajes_covenant(&mut personajes_covenant).expect("Error al iniciar personajes.");
                println!("Resolviendo pacto aleatorio.");
                let (_i1,_i2,_i3) =indices_pacto(&personajes_covenant);

                let __i1 = _i1;
                let __i2 = _i2;
                let __i3 = _i3;

                let mut discriminante : u16 = 0;


                println!("Indices de pacto : {} , {} , {}",_i1,_i2,_i3);         

                // Iniciamos vector
                let  personajes_arkham : Vec<Personaje>;
                // Cargamos los personajes de Arkham Horror desde el CSV
                personajes_arkham = leer_csv_arkham().expect("Error al leer personajes de Arkham Horror");

                println!("Elemento mayor : ");
                // Buscamos el personaje con mayor locura
                match obtener_mayor_locura(&personajes_arkham) {
                    Some(personaje) => {
                        println!("El personaje con mayor locura es: {:?}", personaje);
                        discriminante += u16::from(personaje.locura) + u16::from(personaje.nivel);
                    },
                    None => println!("No hay personajes registrados en el vector."),
                };
                let p_mayor = &personajes_covenant[__i1];
                // Sumamos el nivel
                discriminante+=u16::from(p_mayor.2);
                println!("{:?}",p_mayor);

                println!();

                println!("Elemento menor :");
                // Buscamos el personaje con mayor locura
                match obtener_menor_locura(&personajes_arkham) {
                    Some(personaje) => {
                        println!("El personaje con menor locura es: {:?}", personaje);
                        discriminante += u16::from(personaje.locura) + u16::from(personaje.nivel);
                    },
                    None => println!("No hay personajes registrados en el vector."),
                };
                let p_menor = &personajes_covenant[__i2];
                discriminante+=u16::from(p_menor.2);

                println!("{:?}",p_menor);

                println!();

                println!("Elemento cercano :");
                match obtener_cercano_locura(&personajes_arkham,cercano) {
                    Some(personaje) => {
                        println!("El personaje con locura cercana al valor {}: {:?}",cercano, personaje);
                        discriminante += u16::from(personaje.locura) + u16::from(personaje.nivel);
                    },
                    None => println!("No hay personajes registrados en el vector."),
                }
                let p_cercano = &personajes_covenant[__i3];
                discriminante+=u16::from(p_cercano.2);

                println!("{:?}",p_cercano);

                // Calculo valor discriminante
                println!("Discriminante : {}",discriminante);

            }
        }
    }
}
