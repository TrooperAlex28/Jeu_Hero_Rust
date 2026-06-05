

fn intro() {
    slow_println("Bienvenue dans le jeu dont vous êtes le héros !", 400);
    slow_println("Le Roi vous a convoqué pour retrouver la princesse.", 350);
    slow_println("Dans ce jeu, vous incarnerez un aventurier qui devra faire face à divers défis.", 350);
    slow_println("Choisissez vos actions avec soin pour survivre !", 350);
    slow_println("Vous devez vaincre tous les monstres du donjon maudit.", 300);
    slow_println("Bonne chance !", 500);
    slow_println(" ", 200);
}

fn rand_i32_inclusive(low: i32, high: i32) -> i32 {
    let span = (high - low + 1) as u32;
    low + (rand::random::<u32>() % span) as i32
}
fn rand_u8_exclusive(upper: u8) -> u8 {
    if upper == 0 { 0 } else { (rand::random::<u32>() % upper as u32) as u8 }
}
  

#[derive(Debug)]
struct InfoJoueur {
    points_vies: i32,
    base_attaque: i32,
    defense: i32,
    inventaire: Vec<Potion>,
    equipped: Option<Weapon>,
    equipped_shield: Option<Shield>,
}

#[derive(Debug, Clone)]
enum Weapon {
    Epee { nom: String, attaque: i32 },
    Hache { nom: String, attaque: i32 },
    Masse { nom: String, attaque: i32 },
}
#[derive(Debug, Clone)]
enum Shield {
    Small { nom: String, defense: i32 },
    Large { nom: String, defense: i32 },
}

#[derive(Debug, Clone, Copy)]
enum Difficulty {
    Easy,
    Medium,
    Hard,
}

fn parse_difficulty(s: &str) -> Difficulty {
    match s.trim().to_lowercase().as_str() {
        "f" | "facile" => Difficulty::Easy,
        "m" | "moyen" => Difficulty::Medium,
        "d" | "difficile" => Difficulty::Hard,
        _ => Difficulty::Easy,
    }
}
impl Shield {
    fn nom(&self) -> &str {
        match self {
            Shield::Small { nom, .. } => nom,
            Shield::Large { nom, .. } => nom,
        }
    }
    fn defense(&self) -> i32 {
        match self {
            Shield::Small { defense, .. } => *defense,
            Shield::Large { defense, .. } => *defense,
        }
    }
}

impl Weapon {
    fn nom(&self) -> &str {
        match self {
            Weapon::Epee { nom, .. } => nom,
            Weapon::Hache { nom, .. } => nom,
            Weapon::Masse { nom, .. } => nom,
        }
    }
    fn attaque(&self) -> i32 {
        match self {
            Weapon::Epee { attaque, .. } => *attaque,
            Weapon::Hache { attaque, .. } => *attaque,
            Weapon::Masse { attaque, .. } => *attaque,
        }
    }
}

impl InfoJoueur {
    fn attaque_totale(&self) -> i32 {
        self.base_attaque + self.equipped.as_ref().map(|w| w.attaque()).unwrap_or(0)
    }
}


struct Monstre {
    nom: String,
    points_vies: i32,
    attaque: i32,
}

enum CombatResult {
    Defeated,
    Fled,
    Dead,
}

#[derive(Debug)]
struct Potion {
    nom: String,
    soin: i32,
}
impl Clone for Potion {
    fn clone(&self) -> Self {
        Potion { nom: self.nom.clone(), soin: self.soin }
    }
}


// Petit utilitaire pour événements aléatoires
fn random_event(chance_percent: u8) -> bool {
    // Renvoie true avec une probabilité égale à chance_percent
    let roll: u8 = rand_u8_exclusive(100);
    roll < chance_percent
}
fn read_input(prompt: &str) -> String {
    use std::io::{self, Write};
    print!("{}", prompt);
    let _ = io::stdout().flush();
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    input.trim().to_lowercase()
}

use std::thread;
use std::time::Duration;
use std::io::Write as IoWrite;

fn wait_ms(ms: u64) {
    thread::sleep(Duration::from_millis(ms));
}

fn slow_println(s: &str, ms: u64) {
    println!("{}", s);
    let _ = std::io::stdout().flush();
    wait_ms(ms);
}

fn display_status(j: &InfoJoueur) {
    slow_println("-- État du joueur --", 200);
    let att = j.attaque_totale();
    let def_total = j.defense + j.equipped_shield.as_ref().map(|s| s.defense()).unwrap_or(0);
    slow_println(&format!("PV: {} | Att: {} | Def: {}", j.points_vies, att, def_total), 200);
    slow_println(&format!("Potions: {}", j.inventaire.len()), 200);
    if let Some(eq) = &j.equipped {
        slow_println(&format!("Arme équipée: {} (+{} Att)", eq.nom(), eq.attaque()), 200);
    } else {
        slow_println("Arme équipée: Aucune", 200);
    }
    if let Some(sh) = &j.equipped_shield {
        slow_println(&format!("Bouclier équipé: {} (+{} Def)", sh.nom(), sh.defense()), 200);
    } else {
        slow_println("Bouclier équipé: Aucun", 200);
        slow_println(" ", 200);
    }
}

fn consume_potion(j: &mut InfoJoueur) {
    if let Some(p) = j.inventaire.pop() {
        let max_hp = 100;
        j.points_vies += p.soin;
        if j.points_vies > max_hp {
            j.points_vies = max_hp;
        }
        slow_println(&format!("Vous buvez {} et récupérez {} PV. PV = {}", p.nom, p.soin, j.points_vies), 200);
        slow_println(" ", 200);
    } else {
        slow_println("Vous n'avez aucune potion...", 200);
        slow_println(" ", 200);
    }
}

// Génère un monstre en adaptant PV/attaque selon la difficulté choisie
fn generate_monster(difficulty: Difficulty) -> Monstre {
    let choix = rand_u8_exclusive(3);
    match choix {
        // Troll Frustré
        0 => {
            let (pv, att) = match difficulty {
                Difficulty::Easy => (rand_i32_inclusive(22,28), rand_i32_inclusive(15,19)),
                Difficulty::Medium => (rand_i32_inclusive(25,32), rand_i32_inclusive(19,24)),
                Difficulty::Hard => (rand_i32_inclusive(28,35), rand_i32_inclusive(24,29)),
            };
            Monstre { nom: String::from("Troll Frustré"), points_vies: pv, attaque: att }
        }
        // Squelette Faché
        1 => {
            let (pv, att) = match difficulty {
                Difficulty::Easy => (rand_i32_inclusive(22,28), rand_i32_inclusive(10,15)),
                Difficulty::Medium => (rand_i32_inclusive(25,32), rand_i32_inclusive(15,19)),
                Difficulty::Hard => (rand_i32_inclusive(28,35), rand_i32_inclusive(19,24)),
            };
            Monstre { nom: String::from("Squelette Faché"), points_vies: pv, attaque: att }
        }
        // Ghoul Mécontente
        _ => {
            let (pv, att) = match difficulty {
                Difficulty::Easy => (rand_i32_inclusive(18,22), rand_i32_inclusive(7,10)),
                Difficulty::Medium => (rand_i32_inclusive(20,27), rand_i32_inclusive(12,17)),
                Difficulty::Hard => (rand_i32_inclusive(25,33), rand_i32_inclusive(14,19)),
            };
            Monstre { nom: String::from("Ghoul Mécontente"), points_vies: pv, attaque: att }
        }
    }
}

fn combat(j: &mut InfoJoueur, mut m: Monstre) -> CombatResult {
    slow_println(&format!("Un {} apparaît ! (PV: {}, Att: {})", m.nom, m.points_vies, m.attaque), 200);
    wait_ms(300);
    loop {
        let cmd = read_input("Choix (a = attaquer/ f = fuir/ e = état) > ");
        if cmd == "attaquer" || cmd == "a" {
            // dégâts joueur -> monstre (base + arme équipée)
            let dmg_to_monstre = std::cmp::max(1, j.attaque_totale());
            m.points_vies -= dmg_to_monstre;
            slow_println(&format!("Vous infligez {} dégâts au {}.", dmg_to_monstre, m.nom), 200);
            wait_ms(220);
            if m.points_vies <= 0 {
                slow_println(&format!("Vous avez vaincu le {} !", m.nom), 200);
                slow_println(" ", 200);
                wait_ms(350);
                // chance de looter une potion
                        if random_event(20) {
                    let (_, _, _, _, _, potion) = create_items();
                    if j.inventaire.len() < 3 {
                        j.inventaire.push(potion.clone());
                                slow_println(&format!("Le {} lâche une potion : {}", m.nom, potion.nom), 200);
                                slow_println(" ", 200);
                                wait_ms(200);
                    } else {
                                slow_println(&format!("Le {} a lâché une potion, mais votre inventaire est plein.", m.nom), 200);
                                slow_println(" ", 200);
                                wait_ms(200);
                    }
                }
                return CombatResult::Defeated;
            }
            // monstre contre-attaque
            let def_total = j.defense + j.equipped_shield.as_ref().map(|s| s.defense()).unwrap_or(0);
            let dmg_to_joueur = std::cmp::max(1, m.attaque - def_total);
            j.points_vies -= dmg_to_joueur;
            slow_println(&format!("Le {} vous attaque et inflige {} dégâts. PV = {}", m.nom, dmg_to_joueur, j.points_vies), 200);
            slow_println(" ", 200);
            wait_ms(220);
            if j.points_vies <= 0 {
                    slow_println(" ", 200);
                    slow_println("Vos blessures sont trop graves, vous ne pouvez plus continuer...", 200);
                    slow_println("Et vous succombez à vos blessures.", 200);
                    slow_println(" ", 200);
                return CombatResult::Dead;
            }
        } else if cmd == "fuir" || cmd == "f" {
            // tentative de fuite
            if random_event(50) {
                slow_println(" ", 200);
                slow_println("Vous réussissez à fuir.", 200);
                slow_println(" ", 200);
                wait_ms(180);
                return CombatResult::Fled;
            } else {
                slow_println(&format!("Fuite échouée ! Le {} attaque.", m.nom), 200);
                wait_ms(180);
                let def_total = j.defense + j.equipped_shield.as_ref().map(|s| s.defense()).unwrap_or(0);
                let dmg = std::cmp::max(1, m.attaque - def_total);
                j.points_vies -= dmg;
                slow_println(" ", 200);
                slow_println(&format!("Vous subissez {} dégâts en fuyant. PV = {}", dmg, j.points_vies), 200);
                slow_println(" ", 200);
                wait_ms(200);
                if j.points_vies <= 0 {
                    slow_println(" ", 200);
                    slow_println("Vos blessures sont trop graves, vous ne pouvez plus continuer...", 200);
                    slow_println("Et vous succombez à vos blessures.", 200);
                    return CombatResult::Dead;
                }
            }
        } else if cmd == "etat" || cmd == "e" {
            display_status(j);
            wait_ms(120);
        } else {
            slow_println("Commande inconnue.", 200);
        }
    }
}

fn game_loop(j: &mut InfoJoueur, remaining_monsters: &mut i32, difficulty: Difficulty) {
    slow_println(" ", 200);
    slow_println("Vous êtes dans un donjon.", 200);
    slow_println("Tout au long de votre exploration, vous pouvez rencontrer des monstres ou trouver des objets.", 200);
    slow_println(" ", 200);

    loop {
        wait_ms(100);
        slow_println("Que voulez-vous faire ?", 200);
        slow_println("Tapez 'a' pour avancer, 'p' pour potion, 'e' pour état, 'q' pour quitter.", 200);
        slow_println(" ", 200);
        let cmd = read_input("> ");
        match cmd.as_str() {
            "avancer" | "a" => {
                // 40% chance de tomber sur un ennemi
                if random_event(40) {
                    let monstre = generate_monster(difficulty);
                    match combat(j, monstre) {
                        CombatResult::Defeated => {
                            *remaining_monsters -= 1;
                                slow_println(&format!("Monstres restants: {}", remaining_monsters), 200);
                                slow_println(" ", 200);
                            if *remaining_monsters <= 0 {
                                slow_println("🎉 VICTOIRE ! Vous avez vaincu tous les monstres !", 200);
                                slow_println("👸 Vous foncez vers le cachot et libérez la princesse.", 200);
                                slow_println("🏰 Vous retournez au château avec la princesse.", 200);
                                slow_println("🏰 Le roi vous remercie et vous êtes célébré comme un héros. Fin du jeu. 🎉", 200);
                                break;
                            }
                        }
                        CombatResult::Fled => { /* nothing, continue the loop */ }
                        CombatResult::Dead => { slow_println("Fin de la partie.", 200); break; }
                    }
                } else if random_event(30) {
                    // trouvaille de potion
                    let (_, _, _, _, _, potion) = create_items();
                    if j.inventaire.len() < 3 {
                        j.inventaire.push(potion.clone());
                        slow_println(&format!("Vous trouvez une potion : {}", potion.nom), 200);
                        wait_ms(220);
                    } else {
                        slow_println("Vous trouvez une potion, mais l'inventaire est plein.", 200);
                        wait_ms(220);
                    }
                } else if random_event(20) {
                    // trouvaille d'une arme
                        let (w1, w2, w3, _, _, _) = create_items();
                        let choix = rand_u8_exclusive(3);
                    let found = match choix {
                        0 => w1,
                        1 => w2,
                        _ => w3,
                    };
                    slow_println(&format!("Vous trouvez une arme: {} (+{} Att)", found.nom(), found.attaque()), 200);
                    wait_ms(240);
                    let equip = read_input("Voulez-vous l'équiper ? (o/n) > ");
                    if equip == "o" || equip == "oui" || equip == "y" {
                        j.equipped = Some(found.clone());
                        slow_println(&format!("Vous équipez {}.", j.equipped.as_ref().unwrap().nom()), 200);
                        wait_ms(160);
                    } else {
                        slow_println("Vous laissez l'arme.", 200);
                        wait_ms(140);
                    }
                    } else if random_event(15) {
                        // trouvaille d'un bouclier
                        let ( _w1, _w2, _w3, s1, s2, _p) = create_items();
                        let choix = rand_u8_exclusive(2);
                        // s1 et s2 sont déjà des Shield -> cloner directement
                        let found_shield = if choix == 0 { s1.clone() } else { s2.clone() };
                        slow_println(&format!("Vous trouvez un bouclier: {} (+{} Def)", found_shield.nom(), found_shield.defense()), 200);
                        wait_ms(240);
                        let equip_sh = read_input("Voulez-vous l'équiper ? (o/n) > ");
                        if equip_sh == "o" || equip_sh == "oui" {
                            j.equipped_shield = Some(found_shield.clone());
                            slow_println(&format!("Vous équipez {}.", j.equipped_shield.as_ref().unwrap().nom()), 200);
                            wait_ms(160);
                        } else {
                            slow_println("Vous laissez le bouclier.", 200);
                            wait_ms(140);
                        }
                    } else {
                    slow_println("Rien d'intéressant ici...", 200);
                    slow_println(" ", 200);
                    wait_ms(120);
                }
            }
            "potion" | "p" => consume_potion(j),
            "etat" | "e" => display_status(j),
            "quitter" | "q" => { slow_println(" ", 200);
                                slow_println("Vous avez abandonné la quête.", 200);
                                slow_println("La princesse sera dévorée par les monstres...", 200);
                                print!("Je vous remercie d'avoir joué... mais la princesse elle..."); 
                                slow_println(" ", 200);
                                break; }
            _ => slow_println("Commande non reconnue. (avancer/potion/etat/quitter)", 200),

        }
        if j.points_vies <= 0 {
            slow_println("Fin de la partie.", 200);
            slow_println(" ", 200);
            break;
        }
    }
}

fn create_items() -> (Weapon, Weapon, Weapon, Shield, Shield, Potion) {
    let épée = Weapon::Epee { nom: String::from("Épée de base"), attaque: 10 };
    let hache = Weapon::Hache { nom: String::from("Hache de guerre"), attaque: 15 };
    let masse = Weapon::Masse { nom: String::from("Masse d'armes"), attaque: 20 };
    let bouclier = Shield::Small { nom: String::from("Bouclier de base"), defense: 5 };
    let grand_bouclier = Shield::Large { nom: String::from("Grand Bouclier"), defense: 10 };
    let potion = Potion {
        nom: String::from("Potion de soin"),
        soin: rand_i32_inclusive(15,30),
    };

    (épée, hache, masse, bouclier, grand_bouclier, potion)
}

fn main() {
    slow_println("Jeu dont vous etes le héros !", 200);
    slow_println(" ", 200);
    intro();

    // Choix de la difficulté et initialisation du nombre de monstres
    slow_println("Choisissez la difficulté : f = Facile (5 monstres), m = Moyen (7 monstres), d = Difficile (10 monstres)", 200);
    slow_println(" ", 200);
    let mut difficulty = String::new();
    std::io::stdin().read_line(&mut difficulty).unwrap();
    let difficulty = parse_difficulty(&difficulty);

    let mut nb_monstres = match difficulty {
        Difficulty::Easy => 5,
        Difficulty::Medium => 7,
        Difficulty::Hard => 10,
    };

    // Crée les objets de départ et équipe le joueur d'une épée de base
    let (épée_de_base, _hache, _masse, _bouclier, _grand_bouclier, potion) = create_items();
    let mut joueur = InfoJoueur { points_vies: 100, base_attaque: 10, defense: 5, inventaire: vec![], equipped: Some(épée_de_base), equipped_shield: None };
    // Donne une potion initiale
    joueur.inventaire.push(potion);
    if joueur.points_vies <= 0 {
        slow_println(" ", 200);
        slow_println("Vous avez succombé à vos blessures !", 200);
        print!("La princesse sera dévorée par les monstres...");
        print!("Je vous remercie d'avoir joué... mais la princesse elle...");
        slow_println(" ", 200);
    } else if nb_monstres <= 0 {
        slow_println(" ", 200);
        slow_println("🎉 VICTOIRE ! Vous avez vaincu tous les monstres !", 200);
        slow_println("👸 La princesse est sauvée !", 200);
        slow_println("👑 Le Roi vous nomme Chevalier du Royaume !", 200);
        slow_println("Je vous remercie d'avoir joué !", 200);
        slow_println(" ", 200);
    }

    // Lancer la boucle de jeu interactive
    game_loop(&mut joueur, &mut nb_monstres, difficulty);
}
