use super::*;

const PINK: Rgba = Rgba::hex(0xFF5FA2);
const PINK_DEEP: Rgba = Rgba::hex(0xC2185B);
const ORANGE: Rgba = Rgba::hex(0xFFA24C);
const INK: Rgba = Rgba::hex(0x14081C);
const BLUE: Rgba = Rgba::hex(0x7CA8FF);
const GREEN: Rgba = Rgba::hex(0x3DDC84);
const PANEL_BG: Rgba = Rgba::hex(0x0C0712).with_alpha(232);
const ROW_BG: Rgba = Rgba::hex(0x1A0F24).with_alpha(215);
const ROW_ON: Rgba = Rgba::hex(0xF5EEF8);
const SKYLINE: Rgba = Rgba::hex(0x05030A);
pub(crate) const VK_F6: usize = 0x75;
const VK_A: usize = 0x41;
const VK_P: usize = 0x50;
const VISIBLE: usize = 9;
const AMOUNTS: [i64; 12] = [50, 100, 150, 250, 500, 750, 1000, 1500, 2500, 5000, 10000, 25000];
const FACTURE_MOTIFS: [&str; 7] = ["Prestation", "Réparation", "Soins", "Course de taxi", "Conseil juridique", "Article", "Livraison"];
const AMENDE_MOTIFS: [&str; 6] = ["Excès de vitesse", "Feu rouge grillé", "Stationnement gênant", "Conduite dangereuse", "Outrage", "Refus d'obtempérer"];
const ARREST_MOTIFS: [&str; 5] = ["Délit de fuite", "Vol", "Agression", "Trouble à l'ordre public", "Possession illégale"];

static OPEN: AtomicBool = AtomicBool::new(false);
static JOBS: Mutex<Jobs> = Mutex::new(Jobs::new());

#[derive(Clone, Copy, PartialEq)]
enum Page {
    Menu,
    Pick,
    Form,
    Casier,
    Urgences,
    Factures,
    Societe,
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Facture,
    Amende,
    Arrest,
}

#[derive(Clone, Copy, PartialEq)]
enum Act {
    None,
    Service,
    Facturer,
    Amende,
    Casier,
    Arrest,
    Urgences,
    Alerte,
    Factures,
    Societe,
    Pick(usize),
    Submit,
    Take(usize),
    Pay(usize),
    Deposit,
    Withdraw,
    Emp(usize),
    Recruit,
    Fire,
}

struct Menu {
    nom: String,
    label: String,
    grade: String,
    salaire: i64,
    duty: bool,
    patron: bool,
    urgence: bool,
    appels: u32,
    factures: u32,
    team: Vec<(String, String)>,
}

struct Client {
    id: String,
    name: String,
    dist: String,
}

struct Casier {
    id: String,
    name: String,
    points: u32,
    max: u32,
    rows: Vec<Vec<String>>,
}

struct Calls {
    units: String,
    rows: Vec<Vec<String>>,
}

struct Bills {
    bank: i64,
    rows: Vec<Vec<String>>,
}

struct Emp {
    id: String,
    name: String,
    grade: i64,
    label: String,
    duty: bool,
    me: bool,
}

struct Soc {
    account: i64,
    minutes: String,
    salaire: i64,
    staff: Vec<Emp>,
}

struct Jobs {
    page: Page,
    sel: usize,
    kind: Kind,
    row: usize,
    client: usize,
    amount: usize,
    motif: usize,
    deposit: usize,
    withdraw: usize,
    emp: usize,
    confirm: bool,
    menu: Option<Menu>,
    clients: Vec<Client>,
    casier: Option<Casier>,
    calls: Option<Calls>,
    bills: Option<Bills>,
    soc: Option<Soc>,
}

impl Jobs {
    const fn new() -> Self {
        Self {
            page: Page::Menu,
            sel: 0,
            kind: Kind::Facture,
            row: 0,
            client: 0,
            amount: 3,
            motif: 0,
            deposit: 4,
            withdraw: 4,
            emp: 0,
            confirm: false,
            menu: None,
            clients: Vec::new(),
            casier: None,
            calls: None,
            bills: None,
            soc: None,
        }
    }
}

struct Row {
    pre: String,
    label: String,
    sub: Option<(String, Rgba)>,
    right: Right,
    color: Option<Rgba>,
    muted: bool,
}

enum Right {
    None,
    Chevron,
    Badge(String, Rgba, Rgba),
    Text(String, Rgba),
    Pick(String),
    Both(String, Rgba),
}

enum Info {
    Pair(String, String, Rgba),
    Text(String),
    Permit(u32, u32),
    Card(String, String, String, String),
}

struct Frame {
    theme: String,
    title: String,
    sub: String,
    head: String,
    rows: Vec<Row>,
    acts: Vec<Act>,
    info: Vec<Info>,
    hints: Vec<(&'static str, &'static str)>,
}

fn row(label: &str, right: Right) -> Row {
    Row { pre: String::new(), label: label.to_string(), sub: None, right, color: None, muted: false }
}

fn jobs() -> MutexGuard<'static, Jobs> {
    JOBS.lock().unwrap_or_else(|e| e.into_inner())
}

pub(crate) fn open() -> bool {
    OPEN.load(Ordering::Relaxed)
}

pub(crate) fn toggle() {
    if open() {
        OPEN.store(false, Ordering::Relaxed);
        return;
    }
    {
        let mut j = jobs();
        *j = Jobs::new();
    }
    OPEN.store(true, Ordering::Relaxed);
    lock().outbox.push(event("metier:menu", &[]));
}

pub(crate) fn quote(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}

pub(crate) fn event(name: &str, args: &[String]) -> String {
    format!("EVENT {name}\t[{}]", args.join(","))
}

fn hex4(chars: &mut std::str::Chars) -> u32 {
    u32::from_str_radix(&chars.by_ref().take(4).collect::<String>(), 16).unwrap_or(0xFFFD)
}

pub(crate) fn args(payload: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut chars = payload.trim().trim_start_matches('[').chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => {
                let mut s = String::new();
                while let Some(c) = chars.next() {
                    match c {
                        '"' => break,
                        '\\' => match chars.next() {
                            Some('n') => s.push('\n'),
                            Some('t') => s.push('\t'),
                            Some('u') => {
                                let hi = hex4(&mut chars);
                                let code = if (0xD800..0xDC00).contains(&hi) {
                                    chars.next();
                                    chars.next();
                                    0x10000 + ((hi - 0xD800) << 10) + hex4(&mut chars).wrapping_sub(0xDC00)
                                } else {
                                    hi
                                };
                                s.push(char::from_u32(code).unwrap_or('?'));
                            }
                            Some(o) => s.push(o),
                            None => {}
                        },
                        _ => s.push(c),
                    }
                }
                out.push(s);
            }
            ',' | ']' | ' ' => {}
            _ => {
                let mut s = c.to_string();
                for n in chars.by_ref() {
                    if n == ',' || n == ']' {
                        break;
                    }
                    s.push(n);
                }
                out.push(s.trim().to_string());
            }
        }
    }
    out
}

pub(crate) fn lines(raw: Option<&String>) -> Vec<Vec<String>> {
    raw.map(|r| r.split('\n').filter(|l| !l.is_empty()).map(|l| l.split('\t').map(str::to_string).collect()).collect()).unwrap_or_default()
}

fn num(raw: Option<&String>) -> i64 {
    raw.and_then(|v| v.parse().ok()).unwrap_or(0)
}

fn field(v: &[String], i: usize) -> String {
    v.get(i).cloned().unwrap_or_default()
}

pub(crate) fn event_in(name: &str, payload: &str) {
    let a = args(payload);
    let mut j = jobs();
    match name {
        "metier:menu" if a.len() >= 10 => {
            j.menu = Some(Menu {
                nom: a[0].clone(),
                label: a[1].clone(),
                grade: a[2].clone(),
                salaire: num(a.get(3)),
                duty: a[4] == "1",
                patron: a[5] == "1",
                urgence: a[6] == "1",
                appels: num(a.get(7)) as u32,
                factures: num(a.get(8)) as u32,
                team: lines(a.get(9)).into_iter().map(|l| (field(&l, 0), field(&l, 1))).collect(),
            });
        }
        "metier:clients" => {
            j.clients = lines(a.first()).into_iter().map(|l| Client { id: field(&l, 0), name: field(&l, 1), dist: field(&l, 2) }).collect();
            j.client = 0;
        }
        "metier:casier" if a.len() >= 5 => {
            j.casier = Some(Casier { id: a[0].clone(), name: a[1].clone(), points: num(a.get(2)) as u32, max: num(a.get(3)) as u32, rows: lines(a.get(4)) });
            j.sel = j.sel.min(j.casier.as_ref().map_or(0, |c| c.rows.len().saturating_sub(1)));
        }
        "metier:urgences" if a.len() >= 2 => {
            j.calls = Some(Calls { units: a[0].clone(), rows: lines(a.get(1)) });
            j.sel = j.sel.min(j.calls.as_ref().map_or(0, |c| c.rows.len().saturating_sub(1)));
        }
        "metier:factures" if a.len() >= 2 => {
            j.bills = Some(Bills { bank: num(a.first()), rows: lines(a.get(1)) });
            j.sel = j.sel.min(j.bills.as_ref().map_or(0, |c| c.rows.len().saturating_sub(1)));
        }
        "metier:societe" if a.len() >= 4 => {
            let staff = lines(a.get(4))
                .into_iter()
                .map(|l| Emp { id: field(&l, 0), name: field(&l, 1), grade: field(&l, 2).parse().unwrap_or(1), label: field(&l, 3), duty: field(&l, 4) == "1", me: field(&l, 5) == "1" })
                .collect();
            j.soc = Some(Soc { account: num(a.first()), minutes: a[1].clone(), salaire: num(a.get(2)), staff });
            j.emp = 0;
        }
        _ => {}
    }
}

fn money(n: i64) -> String {
    let digits = n.abs().to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(' ');
        }
        out.push(c);
    }
    format!("{}{out} $", if n < 0 { "-" } else { "" })
}

fn motifs(kind: Kind) -> &'static [&'static str] {
    match kind {
        Kind::Facture => &FACTURE_MOTIFS,
        Kind::Amende => &AMENDE_MOTIFS,
        Kind::Arrest => &ARREST_MOTIFS,
    }
}

fn badge(text: &str) -> Right {
    Right::Badge(text.to_string(), Rgba::hex(0x1E9E55), WHITE)
}

fn build(j: &Jobs) -> Frame {
    let m = j.menu.as_ref();
    let theme = m.map_or("inventaire", |m| if m.nom == "chomeur" { "inventaire" } else { m.nom.as_str() }).to_string();
    let title = m.map_or(String::new(), |m| m.label.to_uppercase());
    let mut f = Frame { theme, title, sub: String::new(), head: "MENU MÉTIER".into(), rows: Vec::new(), acts: Vec::new(), info: Vec::new(), hints: Vec::new() };
    let add = |f: &mut Frame, r: Row, a: Act| {
        f.rows.push(r);
        f.acts.push(a);
    };
    let nav = ("↑ ↓", "Naviguer");
    let back = ("Retour", "Retour");
    match j.page {
        Page::Menu => {
            f.hints = vec![nav, ("Entrée", "Valider"), ("Retour", "Fermer")];
            let Some(m) = m else {
                f.info.push(Info::Text("Chargement…".into()));
                return f;
            };
            f.sub = format!("{}, {} par paie", m.grade, money(m.salaire));
            let working = m.nom != "chomeur";
            if working {
                let r = if m.duty { badge("EN SERVICE") } else { Right::None };
                add(&mut f, row(if m.duty { "Fin de service" } else { "Prise de service" }, r), Act::Service);
                add(&mut f, row("Facturer", Right::Chevron), Act::Facturer);
            }
            if m.nom == "police" {
                add(&mut f, row("Amende", Right::Chevron), Act::Amende);
                add(&mut f, row("Casier judiciaire", Right::Chevron), Act::Casier);
                add(&mut f, row("Arrestation", Right::Chevron), Act::Arrest);
            }
            if m.urgence {
                let r = if m.appels > 0 { Right::Both(m.appels.to_string(), ORANGE) } else { Right::Chevron };
                add(&mut f, row("Appels d'urgence", r), Act::Urgences);
                add(&mut f, row("Alerte radio", Right::Chevron), Act::Alerte);
            }
            let r = if m.factures > 0 { Right::Both(m.factures.to_string(), ORANGE) } else { Right::Chevron };
            add(&mut f, row("Mes factures", r), Act::Factures);
            if working {
                let mut r = row("Société", if m.patron { Right::Chevron } else { Right::Text("patron".into(), MUTED) });
                r.muted = !m.patron;
                add(&mut f, r, if m.patron { Act::Societe } else { Act::None });
            }
            if !m.team.is_empty() {
                f.info.push(Info::Text(format!("EN SERVICE {}", m.team.len())));
                for (n, g) in m.team.iter().take(5) {
                    f.info.push(Info::Pair(n.clone(), g.clone(), MUTED));
                }
            }
        }
        Page::Pick => {
            f.theme = "casier".into();
            f.title = "CASIER".into();
            f.sub = "Choisis une personne".into();
            f.head = "PERSONNES PROCHES".into();
            f.hints = vec![nav, ("Entrée", "Ouvrir"), back];
            for (i, c) in j.clients.iter().enumerate() {
                add(&mut f, row(&c.name, Right::Text(format!("{} m", c.dist), MUTED)), Act::Pick(i));
            }
            if j.clients.is_empty() {
                f.info.push(Info::Text("Personne à moins de 5 m.".into()));
            }
        }
        Page::Form => {
            let (sub, head, submit, note) = match j.kind {
                Kind::Facture => ("Facturer un client", "FACTURER", "Envoyer la facture", "Payée par virement sur le compte de la société."),
                Kind::Amende => ("Infliger une amende", "AMENDE", "Infliger l'amende", "Prélevée sur le compte bancaire."),
                Kind::Arrest => ("Arrêter un suspect", "ARRESTATION", "Inscrire l'arrestation", "Inscrite au casier judiciaire."),
            };
            f.sub = sub.into();
            f.head = head.into();
            f.hints = vec![nav, ("← →", "Choisir"), ("Entrée", "Valider"), back];
            let client = j.clients.get(j.client).map_or(Right::Text("Personne à proximité".into(), MUTED), |c| Right::Pick(format!("{}  {} m", c.name, c.dist)));
            add(&mut f, row("Client", client), Act::None);
            if j.kind != Kind::Arrest {
                add(&mut f, row("Montant", Right::Pick(money(AMOUNTS[j.amount]))), Act::None);
            }
            add(&mut f, row("Motif", Right::Pick(motifs(j.kind)[j.motif].to_string())), Act::None);
            let mut r = row(submit, Right::Chevron);
            r.color = Some(PINK);
            add(&mut f, r, Act::Submit);
            f.info.push(Info::Pair("Personnes à moins de 5 m".into(), j.clients.len().to_string(), WHITE));
            f.info.push(Info::Text(note.into()));
        }
        Page::Casier => {
            f.theme = "casier".into();
            f.title = "CASIER".into();
            f.head = "HISTORIQUE".into();
            f.hints = vec![nav, ("A", "Amende"), ("P", "Points"), back];
            let Some(c) = &j.casier else {
                f.info.push(Info::Text("Chargement…".into()));
                return f;
            };
            f.sub = format!("{}, ID {}", c.name, c.id);
            for e in &c.rows {
                let kind = field(e, 1);
                let amount = field(e, 3);
                let right = if !amount.is_empty() {
                    Right::Text(money(amount.parse().unwrap_or(0)), ORANGE)
                } else if kind.starts_with("Arrestation") {
                    Right::Text("Arrestation".into(), PINK)
                } else if let Some(p) = kind.strip_prefix("Retrait de ").and_then(|k| k.split(' ').next()) {
                    Right::Text(format!("−{p} pts"), BLUE)
                } else {
                    Right::Text(kind, MUTED)
                };
                let mut r = row(&field(e, 2), right);
                r.pre = field(e, 0).chars().take(5).collect();
                add(&mut f, r, Act::None);
            }
            f.info.push(Info::Permit(c.points, c.max));
            match c.rows.get(j.sel) {
                Some(e) => f.info.push(Info::Text(format!("Agent : {}.", field(e, 4)))),
                None => f.info.push(Info::Text("Casier vierge.".into())),
            }
        }
        Page::Urgences => {
            f.head = "APPELS 911".into();
            f.hints = vec![nav, ("Entrée", "Prendre"), back];
            let Some(c) = &j.calls else {
                f.info.push(Info::Text("Chargement…".into()));
                return f;
            };
            f.sub = format!("Central, {} unités en service", c.units);
            for (i, e) in c.rows.iter().enumerate() {
                let mut r = row(&field(e, 1), Right::Both(format!("{} m", field(e, 2)), MUTED));
                r.pre = field(e, 0);
                add(&mut f, r, Act::Take(i));
            }
            match c.rows.get(j.sel) {
                Some(e) => f.info.push(Info::Card(field(e, 1).to_uppercase(), field(e, 4).to_uppercase(), field(e, 3), format!("À {} m", field(e, 2)))),
                None => f.info.push(Info::Text("Aucun appel en attente.".into())),
            }
        }
        Page::Factures => {
            f.theme = "factures".into();
            f.title = "FACTURES".into();
            f.head = "À PAYER".into();
            f.hints = vec![nav, ("Entrée", "Payer"), ("Retour", "Fermer")];
            let Some(b) = &j.bills else {
                f.info.push(Info::Text("Chargement…".into()));
                return f;
            };
            let total: i64 = b.rows.iter().map(|e| num(e.get(2))).sum();
            f.sub = format!("{} à payer", money(total));
            for (i, e) in b.rows.iter().enumerate() {
                let mut r = row(&field(e, 0), Right::Text(money(num(e.get(2))), WHITE));
                r.sub = Some((field(e, 1), MUTED));
                add(&mut f, r, Act::Pay(i));
            }
            f.info.push(Info::Pair("Solde bancaire".into(), money(b.bank), WHITE));
            if let Some(e) = b.rows.get(j.sel) {
                let left = b.bank - num(e.get(2));
                f.info.push(Info::Pair("Après paiement".into(), money(left), if left < 0 { DANGER_LIGHT } else { GREEN }));
            } else {
                f.info.push(Info::Text("Aucune facture.".into()));
            }
        }
        Page::Societe => {
            f.sub = "Gestion de la société".into();
            f.head = "SOCIÉTÉ".into();
            f.hints = vec![nav, ("← →", "Grade"), ("Entrée", "Valider"), back];
            let Some(s) = &j.soc else {
                f.info.push(Info::Text("Chargement…".into()));
                return f;
            };
            add(&mut f, row("Compte", Right::Text(money(s.account), WHITE)), Act::None);
            add(&mut f, row("Déposer", Right::Pick(money(AMOUNTS[j.deposit]))), Act::Deposit);
            add(&mut f, row("Retirer", Right::Pick(money(AMOUNTS[j.withdraw]))), Act::Withdraw);
            for (i, e) in s.staff.iter().enumerate() {
                let right = if e.me { Right::Text(e.label.clone(), MUTED) } else { Right::Pick(e.label.clone()) };
                let mut r = row(&e.name, right);
                r.sub = Some((if e.duty { "en service" } else { "absent" }.to_string(), MUTED));
                add(&mut f, r, Act::Emp(i));
            }
            add(&mut f, row("Recruter un joueur proche", Right::Chevron), Act::Recruit);
            let fired = s.staff.get(j.emp).filter(|e| !e.me);
            let label = match (j.confirm, fired) {
                (true, Some(e)) => format!("Confirmer : licencier {} ?", e.name),
                _ => "Licencier".to_string(),
            };
            let mut r = row(&label, Right::Chevron);
            r.color = Some(PINK);
            add(&mut f, r, Act::Fire);
            f.info.push(Info::Pair(format!("Paies toutes les {} min", s.minutes), money(s.salaire), WHITE));
            f.info.push(Info::Pair("Employés connectés".into(), s.staff.len().to_string(), WHITE));
        }
    }
    f
}

pub(crate) fn key_down(vk: usize) {
    let mut out = Vec::new();
    handle(&mut jobs(), vk, &mut out);
    if !out.is_empty() {
        lock().outbox.extend(out);
    }
}

fn cycle(v: usize, len: usize, right: bool) -> usize {
    if right { (v + 1) % len } else { (v + len - 1) % len }
}

fn go(j: &mut Jobs, page: Page, out: &mut Vec<String>, ask: &[&str]) {
    j.page = page;
    j.sel = 0;
    j.row = 0;
    j.confirm = false;
    for e in ask {
        out.push(event(e, &[]));
    }
}

fn open_form(j: &mut Jobs, kind: Kind, out: &mut Vec<String>) {
    j.kind = kind;
    j.motif = 0;
    j.clients.clear();
    go(j, Page::Form, out, &["metier:clients"]);
}

fn handle(j: &mut Jobs, vk: usize, out: &mut Vec<String>) {
    let f = build(j);
    let n = f.rows.len();
    if vk != VK_RETURN {
        j.confirm = false;
    }
    let left_right = vk == VK_LEFT || vk == VK_RIGHT;
    match vk {
        VK_ESCAPE | VK_BACK => {
            if j.page == Page::Menu {
                OPEN.store(false, Ordering::Relaxed);
            } else {
                go(j, Page::Menu, out, &["metier:menu"]);
            }
        }
        VK_UP | VK_DOWN if n > 0 => {
            j.sel = cycle(j.sel, n, vk == VK_DOWN);
            if j.page == Page::Form {
                j.row = j.sel;
            }
            if let Some(Act::Emp(i)) = f.acts.get(j.sel) {
                j.emp = *i;
            }
        }
        VK_A | VK_P if j.page == Page::Casier => {
            let Some(c) = &j.casier else { return };
            if vk == VK_A {
                let person = Client { id: c.id.clone(), name: c.name.clone(), dist: String::new() };
                j.kind = Kind::Amende;
                j.motif = 0;
                j.clients = vec![person];
                j.client = 0;
                j.page = Page::Form;
                j.sel = 0;
            } else if let Some(e) = c.rows.get(j.sel) {
                out.push(event("metier:points", &[c.id.clone(), "1".into(), quote(&field(e, 2))]));
            }
        }
        _ if left_right => {
            let right = vk == VK_RIGHT;
            match (j.page, f.acts.get(j.sel).copied().unwrap_or(Act::None)) {
                (Page::Form, _) => {
                    let amount_row = j.kind != Kind::Arrest;
                    match (j.sel, amount_row) {
                        (0, _) if !j.clients.is_empty() => j.client = cycle(j.client, j.clients.len(), right),
                        (1, true) => j.amount = cycle(j.amount, AMOUNTS.len(), right),
                        (1, false) | (2, true) => j.motif = cycle(j.motif, motifs(j.kind).len(), right),
                        _ => {}
                    }
                }
                (Page::Societe, Act::Deposit) => j.deposit = cycle(j.deposit, AMOUNTS.len(), right),
                (Page::Societe, Act::Withdraw) => j.withdraw = cycle(j.withdraw, AMOUNTS.len(), right),
                (Page::Societe, Act::Emp(i)) => {
                    if let Some(e) = j.soc.as_ref().and_then(|s| s.staff.get(i)).filter(|e| !e.me) {
                        let grade = if right { e.grade + 1 } else { (e.grade - 1).max(1) };
                        out.push(event("metier:grade", &[e.id.clone(), grade.to_string()]));
                    }
                }
                _ => {}
            }
        }
        VK_RETURN => act(j, f.acts.get(j.sel).copied().unwrap_or(Act::None), out),
        _ => {}
    }
}

fn act(j: &mut Jobs, a: Act, out: &mut Vec<String>) {
    match a {
        Act::Service => out.push(event("metier:service", &[])),
        Act::Facturer => open_form(j, Kind::Facture, out),
        Act::Amende => open_form(j, Kind::Amende, out),
        Act::Arrest => open_form(j, Kind::Arrest, out),
        Act::Casier => {
            j.clients.clear();
            go(j, Page::Pick, out, &["metier:clients"]);
        }
        Act::Pick(i) => {
            if let Some(c) = j.clients.get(i) {
                out.push(event("metier:casier", &[c.id.clone()]));
                j.casier = None;
                j.page = Page::Casier;
                j.sel = 0;
            }
        }
        Act::Urgences => {
            j.calls = None;
            go(j, Page::Urgences, out, &["metier:urgences"]);
        }
        Act::Alerte => out.push(event("metier:alerte", &[])),
        Act::Factures => {
            j.bills = None;
            go(j, Page::Factures, out, &["metier:factures"]);
        }
        Act::Societe => {
            j.soc = None;
            go(j, Page::Societe, out, &["metier:societe"]);
        }
        Act::Take(i) => out.push(event("metier:prendre", &[(i + 1).to_string()])),
        Act::Pay(i) => out.push(event("metier:payer", &[(i + 1).to_string()])),
        Act::Deposit => out.push(event("metier:depot", &[AMOUNTS[j.deposit].to_string()])),
        Act::Withdraw => out.push(event("metier:retrait", &[AMOUNTS[j.withdraw].to_string()])),
        Act::Recruit => out.push(event("metier:recruter", &[])),
        Act::Fire => {
            let target = j.soc.as_ref().and_then(|s| s.staff.get(j.emp)).filter(|e| !e.me).map(|e| e.id.clone());
            if let Some(id) = target {
                if j.confirm {
                    out.push(event("metier:virer", &[id]));
                    j.confirm = false;
                } else {
                    j.confirm = true;
                }
            }
        }
        Act::Submit => {
            let Some(c) = j.clients.get(j.client) else { return };
            let motif = quote(motifs(j.kind)[j.motif]);
            let amount = AMOUNTS[j.amount].to_string();
            let id = c.id.clone();
            match j.kind {
                Kind::Facture => out.push(event("metier:facturer", &[id, amount, motif])),
                Kind::Amende => out.push(event("metier:amende", &[id, amount, motif])),
                Kind::Arrest => out.push(event("metier:arrestation", &[id, motif])),
            }
            go(j, Page::Menu, out, &["metier:menu"]);
        }
        Act::Emp(_) | Act::None => {}
    }
}

struct Theme {
    bg: [u32; 2],
    glow: [(u32, f32, f32, f32); 2],
    accent: u32,
}

fn theme(key: &str) -> (Theme, &'static str) {
    let t = |bg, glow, accent| Theme { bg, glow, accent };
    match key {
        "police" => (t([0x060B24, 0x0E1C5C], [(0x2F6BFF, 70.0, 20.0, 150.0), (0xFF2D55, 300.0, 15.0, 130.0)], 0x7CA8FF), "badge"),
        "ems" => (t([0x1A0508, 0x5C0E1A], [(0xFF3B3B, 300.0, 10.0, 160.0), (0xFFFFFF, 90.0, 0.0, 90.0)], 0xFF8A8A), "cross"),
        "mecano" => (t([0x140A02, 0x4A2304], [(0xFF8A1F, 280.0, 30.0, 170.0), (0xFFD27A, 60.0, 0.0, 90.0)], 0xFFB061), "wrench"),
        "taxi" => (t([0x141002, 0x3D3104], [(0xFFD21F, 300.0, 20.0, 170.0), (0xFF9F1F, 60.0, 0.0, 100.0)], 0xFFE27A), "taxi"),
        "journaliste" => (t([0x0E0418, 0x3A0E5C], [(0xB46BFF, 290.0, 10.0, 160.0), (0xFF5FA2, 70.0, 10.0, 110.0)], 0xD2A6FF), "camera"),
        "avocat" => (t([0x0D0A04, 0x3A2C0C], [(0xE6B84C, 300.0, 20.0, 150.0), (0xFFF1C2, 80.0, 0.0, 80.0)], 0xF0CF7A), "scales"),
        "factures" => (t([0x14051A, 0x5A0E3E], [(0xFF5FA2, 300.0, 10.0, 160.0), (0xFFA24C, 70.0, 0.0, 110.0)], 0xFF9CC6), "receipt"),
        "casier" => (t([0x05081A, 0x14204A], [(0x2F6BFF, 300.0, 10.0, 150.0), (0xFF2D55, 60.0, 0.0, 90.0)], 0x7CA8FF), "print"),
        _ => (t([0x04100F, 0x0C3A38], [(0x2DE0C8, 300.0, 10.0, 160.0), (0xFFA24C, 70.0, 0.0, 90.0)], 0x7FF0DF), "bag"),
    }
}

fn seeded(seed: &mut u32) -> f32 {
    *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
    (*seed >> 8) as f32 / (1u32 << 24) as f32
}

fn outline(p: &mut Painter, r: Rect, color: Rgba, stroke: f32, radius: f32) {
    p.border(r, color, stroke, radius, None);
}

fn icon(p: &mut Painter, kind: &str, cx: f32, cy: f32, u: f32, c: Rgba) {
    let w = 0.3 * u;
    let line = |p: &mut Painter, a: (f32, f32), b: (f32, f32)| p.segment([cx + a.0 * u, cy + a.1 * u], [cx + b.0 * u, cy + b.1 * u], w, c);
    match kind {
        "badge" => {
            let pts = [(0.0, -4.2), (3.3, -3.0), (3.3, 0.5), (0.0, 4.2), (-3.3, 0.5), (-3.3, -3.0), (0.0, -4.2)];
            for pair in pts.windows(2) {
                line(p, pair[0], pair[1]);
            }
            let star = Rect::new(cx - 1.3 * u, cy - 1.6 * u, 2.6 * u, 2.6 * u);
            p.shape(star, Shape::TriangleUp, c);
            p.shape(Rect::new(star.x, star.y + 0.7 * u, star.w, star.h), Shape::TriangleDown, c);
        }
        "cross" => {
            outline(p, Rect::new(cx - 3.8 * u, cy - 1.4 * u, 7.6 * u, 2.8 * u), c, w, 0.6 * u);
            outline(p, Rect::new(cx - 1.4 * u, cy - 3.8 * u, 2.8 * u, 7.6 * u), c, w, 0.6 * u);
        }
        "wrench" => {
            line(p, (-3.0, 3.4), (2.2, -1.8));
            outline(p, Rect::new(cx + 0.9 * u, cy - 4.1 * u, 3.0 * u, 3.0 * u), c, w, 1.5 * u);
        }
        "taxi" => {
            outline(p, Rect::new(cx - 4.2 * u, cy - 0.6 * u, 8.4 * u, 3.0 * u), c, w, 0.8 * u);
            outline(p, Rect::new(cx - 2.2 * u, cy - 2.6 * u, 4.4 * u, 2.0 * u), c, w, 0.6 * u);
            p.rect(Rect::new(cx - 3.0 * u, cy + 2.2 * u, 1.4 * u, 1.0 * u), c, 0.3 * u);
            p.rect(Rect::new(cx + 1.6 * u, cy + 2.2 * u, 1.4 * u, 1.0 * u), c, 0.3 * u);
        }
        "camera" => {
            outline(p, Rect::new(cx - 4.4 * u, cy - 2.6 * u, 6.6 * u, 5.2 * u), c, w, 0.6 * u);
            outline(p, Rect::new(cx - 3.0 * u, cy - 1.5 * u, 3.0 * u, 3.0 * u), c, w, 1.5 * u);
            line(p, (2.2, -0.8), (4.4, -2.2));
            line(p, (4.4, -2.2), (4.4, 2.2));
            line(p, (4.4, 2.2), (2.2, 0.8));
        }
        "scales" => {
            line(p, (0.0, -3.6), (0.0, 3.6));
            line(p, (-3.6, -2.4), (3.6, -2.4));
            line(p, (-3.6, -2.4), (-4.4, 0.4));
            line(p, (-3.6, -2.4), (-2.8, 0.4));
            line(p, (-4.4, 0.4), (-2.8, 0.4));
            line(p, (3.6, -2.4), (2.8, 0.4));
            line(p, (3.6, -2.4), (4.4, 0.4));
            line(p, (2.8, 0.4), (4.4, 0.4));
            line(p, (-1.6, 3.6), (1.6, 3.6));
        }
        "receipt" => {
            outline(p, Rect::new(cx - 2.8 * u, cy - 3.8 * u, 5.6 * u, 7.6 * u), c, w, 0.5 * u);
            for k in 0..3 {
                line(p, (-1.6, -2.0 + k as f32 * 1.3), (1.6, -2.0 + k as f32 * 1.3));
            }
        }
        "print" => {
            for r in [3.8, 2.8, 1.8, 0.8] {
                outline(p, Rect::new(cx - r * u, cy - r * u, 2.0 * r * u, 2.0 * r * u), c, w, r * u);
            }
        }
        _ => outline(p, Rect::new(cx - 3.0 * u, cy - 3.0 * u, 6.0 * u, 6.0 * u), c, w, 1.0 * u),
    }
}

fn banner(p: &mut Painter, r: Rect, key: &str, title: &str, sub: &str, u: f32) {
    let (t, ic) = theme(key);
    let bg = [Rgba::hex(t.bg[0]), Rgba::hex(((t.bg[0] >> 1) & 0x7F7F7F) + ((t.bg[1] >> 1) & 0x7F7F7F)), Rgba::hex(t.bg[1])];
    let accent = Rgba::hex(t.accent);
    p.push_clip(r);
    p.gradient(r, bg, 110.0, 0.0);
    let px = r.w / 400.0;
    for (color, gx, gy, d) in t.glow {
        for i in 0..14 {
            let k = d * px * (1.0 - i as f32 * 0.06);
            let (cx, cy) = (r.x + gx * px, r.y + gy * px);
            p.rect(Rect::new(cx - k * 0.5, cy - k * 0.5, k, k), Rgba::hex(color).with_alpha(9), k * 0.5);
        }
    }
    let mut seed = key.bytes().fold(7u32, |a, b| a.wrapping_mul(31).wrapping_add(b as u32));
    let mut x = r.x;
    while x < r.right() {
        let (bw, bh) = (2.2 * u + seeded(&mut seed) * 2.2 * u, 2.0 * u + seeded(&mut seed) * 4.2 * u);
        p.rect(Rect::new(x, r.bottom() - bh, bw, bh), SKYLINE, 0.0);
        for _ in 0..3 {
            let (wx, wy) = (x + 0.4 * u + seeded(&mut seed) * (bw - 0.8 * u), r.bottom() - bh + 0.5 * u + seeded(&mut seed) * (bh - 0.8 * u));
            p.rect(Rect::new(wx, wy, 0.3 * u, 0.3 * u), accent.with_alpha(150), 0.0);
        }
        x += bw + 0.3 * u;
    }
    p.pop_clip();
    p.rect(Rect::new(r.x, r.bottom() - 0.3 * u, r.w, 0.3 * u), accent, 0.0);
    icon(p, ic, r.right() - 6.0 * u, r.y + r.h * 0.5 - 0.3 * u, 1.05 * u, accent);
    let tt = token(4.9 * u, true);
    p.text(title, r.x + 2.2 * u + 0.1 * u, r.y + 6.3 * u + 0.1 * u, tt, SHADOW, false);
    p.text(title, r.x + 2.2 * u, r.y + 6.3 * u, tt, WHITE, false);
    p.text(sub, r.x + 2.2 * u, r.y + 9.4 * u, token(1.2 * u, true), WHITE, false);
}

fn row_height(u: f32) -> f32 {
    5.0 * u
}

fn info_height(i: &Info, u: f32) -> f32 {
    match i {
        Info::Pair(..) | Info::Text(_) => 2.7 * u,
        Info::Permit(..) => 4.6 * u,
        Info::Card(..) => 8.6 * u,
    }
}

fn draw_row(p: &mut Painter, r: &Row, x: f32, y: f32, w: f32, on: bool, u: f32) {
    let rect = Rect::new(x, y, w, 4.7 * u);
    p.rect(rect, if on { ROW_ON } else { ROW_BG }, 0.2 * u);
    let mid = y + 2.35 * u;
    let tok = token(1.6 * u, true);
    let base = mid + tok.size * 0.36;
    let sub_tok = token(1.45 * u, false);
    let ink = if on { INK } else { WHITE };
    let faint = if on { INK.with_alpha(150) } else { MUTED };
    let mut tx = x + 1.4 * u;
    if !r.pre.is_empty() {
        tx += p.text(&r.pre, tx, mid + sub_tok.size * 0.36, sub_tok, faint, true) + 0.8 * u;
    }
    let label_color = r.color.unwrap_or(if r.muted { faint } else { ink });
    tx += p.text(&r.label, tx, base, tok, label_color, false) + 0.8 * u;
    if let Some((s, _)) = &r.sub {
        p.text(s, tx, mid + sub_tok.size * 0.36, sub_tok, faint, false);
    }
    let mut rx = x + w - 1.4 * u;
    let chevron = token(1.5 * u, true);
    let chev_color = if on { PINK_DEEP } else { faint };
    match &r.right {
        Right::None => {}
        Right::Chevron => {
            p.text_right("›", rx, mid + chevron.size * 0.36, chevron, chev_color, false);
        }
        Right::Text(s, c) => {
            p.text_right(s, rx, base, tok, if on && *c == WHITE { INK } else { *c }, false);
        }
        Right::Badge(s, bg, fg) => {
            let bt = token(1.1 * u, true);
            let bw = p.measure(s, bt, false) + 1.4 * u;
            p.rect(Rect::new(rx - bw, mid - 1.0 * u, bw, 2.0 * u), *bg, 0.4 * u);
            p.text(s, rx - bw + 0.7 * u, mid + bt.size * 0.36, bt, *fg, false);
        }
        Right::Both(s, c) => {
            rx -= p.text_right("›", rx, mid + chevron.size * 0.36, chevron, chev_color, false) - rx;
            rx -= 0.6 * u;
            if *c == ORANGE {
                let bt = token(1.2 * u, true);
                let bw = p.measure(s, bt, false) + 1.2 * u;
                p.rect(Rect::new(rx - bw, mid - 1.0 * u, bw, 2.0 * u), ORANGE, 0.4 * u);
                p.text(s, rx - bw + 0.6 * u, mid + bt.size * 0.36, bt, INK, false);
            } else {
                p.text_right(s, rx, base, sub_tok, faint, true);
            }
        }
        Right::Pick(s) => {
            let right = p.text_right("›", rx, mid + chevron.size * 0.36, chevron, if on { PINK_DEEP } else { PINK }, false);
            let vx = p.text_right(s, right - 0.7 * u, base, token(1.45 * u, true), if on { INK } else { WHITE }, false);
            p.text_right("‹", vx - 0.7 * u, mid + chevron.size * 0.36, chevron, if on { PINK_DEEP } else { PINK }, false);
        }
    }
}

fn draw_info(p: &mut Painter, i: &Info, x: f32, y: f32, w: f32, u: f32) {
    let pad = 1.4 * u;
    let tok = token(1.4 * u, false);
    let bold = token(1.4 * u, true);
    match i {
        Info::Pair(l, v, c) => {
            p.text(l, x + pad, y + 1.9 * u, tok, MUTED, false);
            p.text_right(v, x + w - pad, y + 1.9 * u, bold, *c, true);
        }
        Info::Text(t) => {
            let t = fit(p, t, tok, w - 2.0 * pad);
            p.text(&t, x + pad, y + 1.9 * u, tok, MUTED, false);
        }
        Info::Permit(pts, max) => {
            spaced(p, "PERMIS", x + pad, y + 1.6 * u, token(1.0 * u, true), MUTED, 0.12 * u);
            p.text_right(&format!("{pts} / {max} points"), x + w - pad, y + 2.0 * u, bold, WHITE, true);
            let n = (*max).max(1);
            let gap = 0.3 * u;
            let seg = (w - 2.0 * pad - gap * (n - 1) as f32) / n as f32;
            for k in 0..n {
                let c = if k < *pts { WHITE } else { WHITE.with_alpha(40) };
                p.rect(Rect::new(x + pad + k as f32 * (seg + gap), y + 2.8 * u, seg, 0.5 * u), c, 0.0);
            }
        }
        Info::Card(kicker, rk, title, body) => {
            let small = token(1.0 * u, true);
            spaced(p, kicker, x + pad, y + 1.7 * u, small, MUTED, 0.12 * u);
            let rw = rk.chars().count() as f32 * 0.12 * u + p.measure(rk, small, false);
            spaced(p, rk, x + w - pad - rw, y + 1.7 * u, small, MUTED, 0.12 * u);
            let title = fit(p, title, token(1.9 * u, true), w - 2.0 * pad);
            p.text(&title, x + pad, y + 4.5 * u, token(1.9 * u, true), WHITE, false);
            p.text(body, x + pad, y + 6.9 * u, token(1.4 * u, false), MUTED, false);
        }
    }
}

fn hint_bar(p: &mut Painter, hints: &[(&str, &str)], x: f32, y: f32, u: f32) {
    let key_tok = token(1.0 * u, true);
    let label_tok = token(1.2 * u, true);
    let mut cx = x + 1.4 * u;
    let mid = y + 1.95 * u;
    for (k, l) in hints {
        let kw = p.measure(k, key_tok, false) + 1.0 * u;
        p.rect(Rect::new(cx, mid - 0.95 * u, kw.max(2.0 * u), 1.9 * u), ROW_ON, 0.4 * u);
        p.text(k, cx + (kw.max(2.0 * u) - kw + 1.0 * u) * 0.5, mid + key_tok.size * 0.36, key_tok, INK, false);
        cx += kw.max(2.0 * u) + 0.7 * u;
        cx += p.text(l, cx, mid + label_tok.size * 0.36, label_tok, MUTED, false) + 1.6 * u;
    }
}

pub(crate) fn paint(p: &mut Painter, u: f32) {
    let j = jobs();
    let f = build(&j);
    let (x, y0, pw) = (3.5 * u, 4.4 * u, 44.4 * u);
    let shown = f.rows.len().min(VISIBLE);
    let first = if j.sel >= VISIBLE { j.sel + 1 - VISIBLE } else { 0 };
    let rows_h = if shown > 0 { shown as f32 * row_height(u) + 0.5 * u } else { 0.0 };
    let info_h: f32 = f.info.iter().map(|i| info_height(i, u)).sum::<f32>() + if f.info.is_empty() { 0.0 } else { 1.2 * u };
    let total = 11.1 * u + 0.4 * u + 4.4 * u + 0.6 * u + rows_h + info_h + 0.4 * u + 3.9 * u;
    p.rect(Rect::new(x, y0, pw, total), PANEL_BG, 0.0);
    banner(p, Rect::new(x, y0, pw, 11.1 * u), &f.theme, &f.title, &f.sub, u);
    let mut y = y0 + 11.5 * u;
    let head_tok = token(1.3 * u, true);
    p.rect(Rect::new(x, y, pw, 4.4 * u), ROW_BG, 0.0);
    spaced(p, &f.head, x + 1.4 * u, y + 2.75 * u, head_tok, WHITE, 0.12 * u);
    if !f.rows.is_empty() {
        p.text_right(&format!("{} / {}", j.sel + 1, f.rows.len()), x + pw - 1.4 * u, y + 2.75 * u, token(1.2 * u, true), MUTED, true);
    }
    y += 5.0 * u;
    for (i, r) in f.rows.iter().enumerate().skip(first).take(VISIBLE) {
        draw_row(p, r, x + 0.4 * u, y, pw - 0.8 * u, i == j.sel, u);
        y += row_height(u);
    }
    if shown > 0 {
        y += 0.5 * u;
    }
    if !f.info.is_empty() {
        p.rect(Rect::new(x, y, pw, info_h), ROW_BG, 0.0);
        y += 0.6 * u;
        for i in &f.info {
            draw_info(p, i, x, y, pw, u);
            y += info_height(i, u);
        }
        y += 0.6 * u;
    }
    y += 0.4 * u;
    p.rect(Rect::new(x, y, pw, 3.9 * u), ROW_BG, 0.0);
    hint_bar(p, &f.hints, x, y, u);
    p.set_opacity(1.0);
}
