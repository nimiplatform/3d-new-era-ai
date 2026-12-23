//! Names the program gives what it builds — the boards of a cabinet, the
//! strips of a cove, the slabs of a countertop, a new storey — and the rooms
//! the demo and the agent name, in every language the window speaks.
//!
//! A saved project keeps them in Portuguese, the language the code writes
//! them in; [`shown`] reads them back in the window's language, a number or a
//! size after them and all ("Prateleira 1.2", "Armário 60 × 55 × 87 cm",
//! "Puxador perfil da gaveta 2"). A name nobody generated stays as typed.

use super::Lang;

/// A name in English, Spanish, French, German, Ukrainian, Russian, Chinese
/// and Arabic, in this order. `{}` in the key stands for a number or for
/// another name of this table, and goes where the translation puts it.
type Row = [&'static str; 8];

/// Where `lang` is in a [`Row`]; Portuguese is the key.
const fn column(lang: Lang) -> Option<usize> {
    match lang {
        Lang::Pt => None,
        Lang::En => Some(0),
        Lang::Es => Some(1),
        Lang::Fr => Some(2),
        Lang::De => Some(3),
        Lang::Uk => Some(4),
        Lang::Ru => Some(5),
        Lang::Zh => Some(6),
        Lang::Ar => Some(7),
    }
}

/// Every name the program generates, by the Portuguese it is saved in.
pub(super) const NAMES: &[(&str, Row)] = &[
    // A cabinet's carcass (`newera_joinery::cabinet`).
    (
        "Lateral esquerda",
        [
            "Left side",
            "Lateral izquierdo",
            "Côté gauche",
            "Linke Seitenwand",
            "Ліва боковина",
            "Левая боковина",
            "左侧板",
            "الجانب الأيسر",
        ],
    ),
    (
        "Lateral direita",
        [
            "Right side",
            "Lateral derecho",
            "Côté droit",
            "Rechte Seitenwand",
            "Права боковина",
            "Правая боковина",
            "右侧板",
            "الجانب الأيمن",
        ],
    ),
    (
        "Base",
        [
            "Base panel",
            "Base",
            "Base",
            "Boden",
            "Основа",
            "Основание",
            "底板",
            "القاعدة",
        ],
    ),
    (
        "Tampo",
        [
            "Top",
            "Tapa",
            "Dessus",
            "Oberboden",
            "Кришка",
            "Крышка",
            "顶板",
            "اللوح العلوي",
        ],
    ),
    (
        "Tampo — esquerda do recorte",
        [
            "Top — left of the cutout",
            "Tapa — a la izquierda del recorte",
            "Dessus — à gauche de la découpe",
            "Oberboden — links vom Ausschnitt",
            "Кришка — ліворуч від вирізу",
            "Крышка — слева от выреза",
            "顶板 — 开孔左侧",
            "اللوح العلوي — يسار الفتحة",
        ],
    ),
    (
        "Tampo — direita do recorte",
        [
            "Top — right of the cutout",
            "Tapa — a la derecha del recorte",
            "Dessus — à droite de la découpe",
            "Oberboden — rechts vom Ausschnitt",
            "Кришка — праворуч від вирізу",
            "Крышка — справа от выреза",
            "顶板 — 开孔右侧",
            "اللوح العلوي — يمين الفتحة",
        ],
    ),
    (
        "Tampo — atrás do recorte",
        [
            "Top — behind the cutout",
            "Tapa — detrás del recorte",
            "Dessus — derrière la découpe",
            "Oberboden — hinter dem Ausschnitt",
            "Кришка — за вирізом",
            "Крышка — за вырезом",
            "顶板 — 开孔后方",
            "اللوح العلوي — خلف الفتحة",
        ],
    ),
    (
        "Tampo — frente do recorte",
        [
            "Top — in front of the cutout",
            "Tapa — delante del recorte",
            "Dessus — devant la découpe",
            "Oberboden — vor dem Ausschnitt",
            "Кришка — перед вирізом",
            "Крышка — перед вырезом",
            "顶板 — 开孔前方",
            "اللوح العلوي — أمام الفتحة",
        ],
    ),
    (
        "Fundo",
        [
            "Back panel",
            "Trasera",
            "Panneau arrière",
            "Rückwand",
            "Задня стінка",
            "Задняя стенка",
            "背板",
            "اللوح الخلفي",
        ],
    ),
    (
        "Rodapé frontal",
        [
            "Front plinth",
            "Zócalo frontal",
            "Plinthe avant",
            "Sockelblende",
            "Передній цоколь",
            "Передний цоколь",
            "前踢脚板",
            "الوزرة الأمامية",
        ],
    ),
    (
        "Travessa traseira do rodapé",
        [
            "Rear plinth rail",
            "Travesaño trasero del zócalo",
            "Traverse arrière de plinthe",
            "Hintere Sockelleiste",
            "Задня планка цоколя",
            "Задняя планка цоколя",
            "踢脚后横档",
            "عارضة الوزرة الخلفية",
        ],
    ),
    (
        "Divisória",
        [
            "Divider",
            "División",
            "Séparation",
            "Mittelwand",
            "Перегородка",
            "Перегородка",
            "隔板",
            "فاصل",
        ],
    ),
    (
        "Prateleira",
        [
            "Shelf",
            "Balda",
            "Étagère",
            "Fachboden",
            "Полиця",
            "Полка",
            "层板",
            "رف",
        ],
    ),
    (
        "Base do nicho",
        [
            "Niche bottom",
            "Base del nicho",
            "Fond de niche",
            "Nischenboden",
            "Дно ніші",
            "Дно ниши",
            "电器格底板",
            "قاعدة الكوة",
        ],
    ),
    (
        "Topo do nicho",
        [
            "Niche top",
            "Techo del nicho",
            "Dessus de niche",
            "Nischendecke",
            "Верх ніші",
            "Верх ниши",
            "电器格顶板",
            "سقف الكوة",
        ],
    ),
    (
        "Maleiro",
        [
            "Top shelf",
            "Altillo",
            "Étagère haute",
            "Hutablage",
            "Антресоль",
            "Антресоль",
            "顶柜隔板",
            "رف علوي",
        ],
    ),
    (
        "Tubo cabideiro",
        [
            "Hanging rail",
            "Barra de colgar",
            "Tringle",
            "Kleiderstange",
            "Штанга для одягу",
            "Штанга для одежды",
            "挂衣杆",
            "قضيب التعليق",
        ],
    ),
    // Drawers: `Gaveta 1.2 fundo` is the bottom of the second drawer of the
    // first bay.
    (
        "Gaveta {} lateral esq.",
        [
            "Drawer {} left side",
            "Cajón {} lateral izquierdo",
            "Tiroir {} côté gauche",
            "Schublade {} Seitenwand links",
            "Шухляда {}: ліва боковина",
            "Ящик {}: левая боковина",
            "抽屉 {} 左侧板",
            "الدرج {} الجانب الأيسر",
        ],
    ),
    (
        "Gaveta {} lateral dir.",
        [
            "Drawer {} right side",
            "Cajón {} lateral derecho",
            "Tiroir {} côté droit",
            "Schublade {} Seitenwand rechts",
            "Шухляда {}: права боковина",
            "Ящик {}: правая боковина",
            "抽屉 {} 右侧板",
            "الدرج {} الجانب الأيمن",
        ],
    ),
    (
        "Gaveta {} traseira",
        [
            "Drawer {} back",
            "Cajón {} trasera",
            "Tiroir {} arrière",
            "Schublade {} Rückwand",
            "Шухляда {}: задня стінка",
            "Ящик {}: задняя стенка",
            "抽屉 {} 后板",
            "الدرج {} اللوح الخلفي",
        ],
    ),
    (
        "Gaveta {} contrafrente",
        [
            "Drawer {} inner front",
            "Cajón {} contrafrente",
            "Tiroir {} façade intérieure",
            "Schublade {} Innenfront",
            "Шухляда {}: передня стінка",
            "Ящик {}: передняя стенка",
            "抽屉 {} 内前板",
            "الدرج {} اللوح الأمامي الداخلي",
        ],
    ),
    (
        "Gaveta {} fundo",
        [
            "Drawer {} bottom",
            "Cajón {} fondo",
            "Tiroir {} fond",
            "Schublade {} Boden",
            "Шухляда {}: дно",
            "Ящик {}: дно",
            "抽屉 {} 底板",
            "الدرج {} القاع",
        ],
    ),
    (
        "Frente da gaveta",
        [
            "Drawer front",
            "Frente de cajón",
            "Façade de tiroir",
            "Schubkastenblende",
            "Фасад шухляди",
            "Фасад ящика",
            "抽屉面板",
            "واجهة الدرج",
        ],
    ),
    // Fronts: doors, flaps, sliding leaves, and the blind panels beside them.
    (
        "Porta superior",
        [
            "Upper door",
            "Puerta superior",
            "Porte haute",
            "Obere Tür",
            "Верхні дверцята",
            "Верхняя дверца",
            "上柜门",
            "باب علوي",
        ],
    ),
    (
        "Porta entre nichos",
        [
            "Door between niches",
            "Puerta entre nichos",
            "Porte entre niches",
            "Tür zwischen Nischen",
            "Дверцята між нішами",
            "Дверца между нишами",
            "电器格间柜门",
            "باب بين الكوتين",
        ],
    ),
    (
        "Porta basculante",
        [
            "Lift-up door",
            "Puerta abatible",
            "Porte relevable",
            "Klappe",
            "Підйомні дверцята",
            "Подъёмная дверца",
            "上翻门",
            "باب قلاب",
        ],
    ),
    (
        "Folha de correr",
        [
            "Sliding door",
            "Puerta corredera",
            "Porte coulissante",
            "Schiebetür",
            "Розсувна стулка",
            "Раздвижная створка",
            "推拉门",
            "باب منزلق",
        ],
    ),
    (
        "Painel cego esquerdo",
        [
            "Left blind panel",
            "Panel ciego izquierdo",
            "Panneau fixe gauche",
            "Blende links",
            "Ліва глуха панель",
            "Левая глухая панель",
            "左侧盲板",
            "لوح ثابت أيسر",
        ],
    ),
    (
        "Painel cego direito",
        [
            "Right blind panel",
            "Panel ciego derecho",
            "Panneau fixe droit",
            "Blende rechts",
            "Права глуха панель",
            "Правая глухая панель",
            "右侧盲板",
            "لوح ثابت أيمن",
        ],
    ),
    // What a handle names its front after: `Puxador da gaveta 2`,
    // `Puxador perfil da folha 1`, `Cava Porta superior 1`.
    (
        "da gaveta {}",
        [
            "Drawer {}",
            "Cajón {}",
            "Tiroir {}",
            "Schublade {}",
            "Шухляда {}",
            "Ящик {}",
            "抽屉 {}",
            "الدرج {}",
        ],
    ),
    (
        "da folha {}",
        [
            "Sliding door {}",
            "Puerta corredera {}",
            "Porte coulissante {}",
            "Schiebetür {}",
            "Розсувна стулка {}",
            "Раздвижная створка {}",
            "推拉门 {}",
            "الباب المنزلق {}",
        ],
    ),
    (
        "Cava {}",
        [
            "Grip groove ({})",
            "Uñero ({})",
            "Gorge de préhension ({})",
            "Griffmulde ({})",
            "Фрезерована ручка ({})",
            "Фрезерованная ручка ({})",
            "开槽拉手（{}）",
            "مقبض محفور ({})",
        ],
    ),
    (
        "Puxador perfil {}",
        [
            "Profile handle ({})",
            "Tirador perfil ({})",
            "Poignée profilé ({})",
            "Griffleiste ({})",
            "Ручка-профіль ({})",
            "Ручка-профиль ({})",
            "型材拉手（{}）",
            "مقبض بروفايل ({})",
        ],
    ),
    (
        "Puxador {}",
        [
            "Handle ({})",
            "Tirador ({})",
            "Poignée ({})",
            "Griff ({})",
            "Ручка ({})",
            "Ручка ({})",
            "拉手（{}）",
            "مقبض ({})",
        ],
    ),
    (
        "Apoio do puxador {}",
        [
            "Handle post ({})",
            "Soporte del tirador ({})",
            "Pied de poignée ({})",
            "Griffstütze ({})",
            "Опора ручки ({})",
            "Опора ручки ({})",
            "拉手支脚（{}）",
            "قاعدة المقبض ({})",
        ],
    ),
    (
        "Armário {} × {} × {} cm",
        [
            "Cabinet {} × {} × {} cm",
            "Mueble {} × {} × {} cm",
            "Meuble {} × {} × {} cm",
            "Schrank {} × {} × {} cm",
            "Шафа {} × {} × {} см",
            "Шкаф {} × {} × {} см",
            "柜子 {} × {} × {} cm",
            "خزانة {} × {} × {} سم",
        ],
    ),
    // Ceilings (`newera_joinery::ceiling`): coves and shadow gaps.
    (
        "Placa da sanca",
        [
            "Cove board",
            "Placa del foseado",
            "Plaque de la gorge",
            "Voutenplatte",
            "Плита світлового короба",
            "Плита светового короба",
            "灯槽板",
            "لوح الكرنيش",
        ],
    ),
    (
        "Espelho da sanca",
        [
            "Cove fascia",
            "Frente del foseado",
            "Retombée de la gorge",
            "Voutenblende",
            "Борт світлового короба",
            "Борт светового короба",
            "灯槽侧板",
            "واجهة الكرنيش",
        ],
    ),
    (
        "Fita de LED",
        [
            "LED strip",
            "Tira LED",
            "Ruban LED",
            "LED-Streifen",
            "Світлодіодна стрічка",
            "Светодиодная лента",
            "LED 灯带",
            "شريط إضاءة LED",
        ],
    ),
    (
        "Forro rebaixado",
        [
            "Dropped ceiling",
            "Falso techo",
            "Faux plafond",
            "Abgehängte Decke",
            "Підвісна стеля",
            "Подвесной потолок",
            "吊顶",
            "سقف معلق",
        ],
    ),
    (
        "Espelho do rebaixo",
        [
            "Drop fascia",
            "Frente del falso techo",
            "Retombée du faux plafond",
            "Deckenblende",
            "Борт підвісної стелі",
            "Борт подвесного потолка",
            "吊顶侧板",
            "واجهة السقف المعلق",
        ],
    ),
    (
        "Tabica",
        [
            "Shadow gap",
            "Junta de sombra",
            "Joint creux",
            "Schattenfuge",
            "Тіньовий шов",
            "Теневой шов",
            "工艺缝",
            "فاصل ظل",
        ],
    ),
    (
        "Tabica {} cm",
        [
            "Shadow gap {} cm",
            "Junta de sombra {} cm",
            "Joint creux {} cm",
            "Schattenfuge {} cm",
            "Тіньовий шов {} см",
            "Теневой шов {} см",
            "工艺缝 {} cm",
            "فاصل ظل {} سم",
        ],
    ),
    (
        "Sanca aberta {} cm",
        [
            "Open cove {} cm",
            "Foseado abierto {} cm",
            "Gorge ouverte {} cm",
            "Offene Voute {} cm",
            "Відкритий світловий короб {} см",
            "Открытый световой короб {} см",
            "开放式灯槽 {} cm",
            "كرنيش مفتوح {} سم",
        ],
    ),
    (
        "Sanca fechada {} cm",
        [
            "Closed cove {} cm",
            "Foseado cerrado {} cm",
            "Gorge fermée {} cm",
            "Geschlossene Voute {} cm",
            "Закритий світловий короб {} см",
            "Закрытый световой короб {} см",
            "封闭式灯槽 {} cm",
            "كرنيش مغلق {} سم",
        ],
    ),
    (
        "Sanca invertida {} cm",
        [
            "Inverted cove {} cm",
            "Foseado invertido {} cm",
            "Gorge inversée {} cm",
            "Umgekehrte Voute {} cm",
            "Перевернутий світловий короб {} см",
            "Перевёрнутый световой короб {} см",
            "反向灯槽 {} cm",
            "كرنيش معكوس {} سم",
        ],
    ),
    // Countertops (`newera_joinery::countertop`): the slabs around the
    // cutouts and what sits in them.
    (
        "Tampo {}",
        [
            "Countertop {}",
            "Encimera {}",
            "Plan de travail {}",
            "Arbeitsplatte {}",
            "Стільниця {}",
            "Столешница {}",
            "台面 {}",
            "سطح العمل {}",
        ],
    ),
    (
        "Tampo atrás do recorte {}",
        [
            "Countertop behind cutout {}",
            "Encimera detrás del recorte {}",
            "Plan de travail derrière la découpe {}",
            "Arbeitsplatte hinter Ausschnitt {}",
            "Стільниця за вирізом {}",
            "Столешница за вырезом {}",
            "开孔 {} 后方台面",
            "سطح العمل خلف الفتحة {}",
        ],
    ),
    (
        "Tampo à frente do recorte {}",
        [
            "Countertop in front of cutout {}",
            "Encimera delante del recorte {}",
            "Plan de travail devant la découpe {}",
            "Arbeitsplatte vor Ausschnitt {}",
            "Стільниця перед вирізом {}",
            "Столешница перед вырезом {}",
            "开孔 {} 前方台面",
            "سطح العمل أمام الفتحة {}",
        ],
    ),
    (
        "Tampo com recortes",
        [
            "Countertop with cutouts",
            "Encimera con recortes",
            "Plan de travail avec découpes",
            "Arbeitsplatte mit Ausschnitten",
            "Стільниця з вирізами",
            "Столешница с вырезами",
            "带开孔的台面",
            "سطح عمل بفتحات",
        ],
    ),
    (
        "Bancada {} × {} cm",
        [
            "Countertop {} × {} cm",
            "Encimera {} × {} cm",
            "Plan de travail {} × {} cm",
            "Arbeitsplatte {} × {} cm",
            "Стільниця {} × {} см",
            "Столешница {} × {} см",
            "台面 {} × {} cm",
            "سطح عمل {} × {} سم",
        ],
    ),
    (
        "Torneira",
        [
            "Faucet",
            "Grifo",
            "Robinet",
            "Wasserhahn",
            "Змішувач",
            "Смеситель",
            "水龙头",
            "صنبور",
        ],
    ),
    (
        "Bica da torneira",
        [
            "Faucet spout",
            "Caño del grifo",
            "Bec du robinet",
            "Auslauf",
            "Вилив змішувача",
            "Излив смесителя",
            "水龙头出水嘴",
            "فوهة الصنبور",
        ],
    ),
    (
        "Cuba (fundo)",
        [
            "Sink (bottom)",
            "Fregadero (fondo)",
            "Cuve (fond)",
            "Spülbecken (Boden)",
            "Мийка (дно)",
            "Мойка (дно)",
            "水槽（底部）",
            "الحوض (القاع)",
        ],
    ),
    (
        "Cuba (lado de trás)",
        [
            "Sink (back side)",
            "Fregadero (lado trasero)",
            "Cuve (côté arrière)",
            "Spülbecken (Rückseite)",
            "Мийка (задня стінка)",
            "Мойка (задняя стенка)",
            "水槽（后侧）",
            "الحوض (الجانب الخلفي)",
        ],
    ),
    (
        "Cuba (lado da frente)",
        [
            "Sink (front side)",
            "Fregadero (lado delantero)",
            "Cuve (côté avant)",
            "Spülbecken (Vorderseite)",
            "Мийка (передня стінка)",
            "Мойка (передняя стенка)",
            "水槽（前侧）",
            "الحوض (الجانب الأمامي)",
        ],
    ),
    (
        "Cuba (lado esquerdo)",
        [
            "Sink (left side)",
            "Fregadero (lado izquierdo)",
            "Cuve (côté gauche)",
            "Spülbecken (links)",
            "Мийка (ліва стінка)",
            "Мойка (левая стенка)",
            "水槽（左侧）",
            "الحوض (الجانب الأيسر)",
        ],
    ),
    (
        "Cuba (lado direito)",
        [
            "Sink (right side)",
            "Fregadero (lado derecho)",
            "Cuve (côté droit)",
            "Spülbecken (rechts)",
            "Мийка (права стінка)",
            "Мойка (правая стенка)",
            "水槽（右侧）",
            "الحوض (الجانب الأيمن)",
        ],
    ),
    (
        "Cooktop (vidro)",
        [
            "Cooktop (glass)",
            "Placa de cocción (vidrio)",
            "Plaque de cuisson (verre)",
            "Kochfeld (Glas)",
            "Варильна поверхня (скло)",
            "Варочная панель (стекло)",
            "灶台（玻璃）",
            "سطح الطهي (زجاج)",
        ],
    ),
    (
        "Boca do cooktop",
        [
            "Cooktop burner",
            "Quemador",
            "Foyer de cuisson",
            "Kochzone",
            "Конфорка",
            "Конфорка",
            "灶眼",
            "شعلة الطهي",
        ],
    ),
    (
        "Pé",
        [
            "Leg",
            "Pata",
            "Pied",
            "Fuß",
            "Ніжка",
            "Ножка",
            "支腿",
            "ساق",
        ],
    ),
    (
        "Mão-francesa",
        [
            "Bracket",
            "Escuadra",
            "Équerre",
            "Konsole",
            "Кронштейн",
            "Кронштейн",
            "三角支架",
            "كتيفة",
        ],
    ),
    // Slatted panels (`newera_joinery::slats`).
    (
        "Painel de fundo",
        [
            "Backing panel",
            "Panel de fondo",
            "Panneau de fond",
            "Trägerplatte",
            "Задня панель",
            "Задняя панель",
            "背衬板",
            "لوح الخلفية",
        ],
    ),
    (
        "Ripa",
        [
            "Slat",
            "Listón",
            "Tasseau",
            "Latte",
            "Рейка",
            "Рейка",
            "木条",
            "شريحة",
        ],
    ),
    (
        "Painel ripado {} × {} cm",
        [
            "Slatted panel {} × {} cm",
            "Panel de listones {} × {} cm",
            "Panneau à tasseaux {} × {} cm",
            "Lamellenwand {} × {} cm",
            "Рейкова панель {} × {} см",
            "Реечная панель {} × {} см",
            "格栅板 {} × {} cm",
            "لوح شرائح {} × {} سم",
        ],
    ),
    // Sofas (`newera_joinery::sofa`).
    (
        "Estrutura do encosto",
        [
            "Backrest frame",
            "Estructura del respaldo",
            "Structure du dossier",
            "Rückenlehnengestell",
            "Каркас спинки",
            "Каркас спинки",
            "靠背框架",
            "هيكل المسند",
        ],
    ),
    (
        "Almofada de assento",
        [
            "Seat cushion",
            "Cojín de asiento",
            "Coussin d'assise",
            "Sitzkissen",
            "Подушка сидіння",
            "Подушка сиденья",
            "座垫",
            "وسادة المقعد",
        ],
    ),
    (
        "Almofada de encosto",
        [
            "Back cushion",
            "Cojín de respaldo",
            "Coussin de dossier",
            "Rückenkissen",
            "Подушка спинки",
            "Подушка спинки",
            "靠垫",
            "وسادة الظهر",
        ],
    ),
    (
        "Braço esquerdo",
        [
            "Left arm",
            "Brazo izquierdo",
            "Accoudoir gauche",
            "Armlehne links",
            "Лівий підлокітник",
            "Левый подлокотник",
            "左扶手",
            "المسند الأيسر",
        ],
    ),
    (
        "Braço direito",
        [
            "Right arm",
            "Brazo derecho",
            "Accoudoir droit",
            "Armlehne rechts",
            "Правий підлокітник",
            "Правый подлокотник",
            "右扶手",
            "المسند الأيمن",
        ],
    ),
    (
        "Sofá {} módulos {} cm",
        [
            "Sofa, {} modules, {} cm",
            "Sofá de {} módulos, {} cm",
            "Canapé {} modules, {} cm",
            "Sofa, {} Module, {} cm",
            "Диван, модулів: {}, {} см",
            "Диван, модулей: {}, {} см",
            "沙发，{} 个模块，{} cm",
            "أريكة، {} وحدات، {} سم",
        ],
    ),
    // Fillers closing a cabinet run (`newera_joinery::run`).
    (
        "Tamponamento",
        [
            "Filler panel",
            "Panel de relleno",
            "Fileur",
            "Passleiste",
            "Доборна планка",
            "Доборная планка",
            "封板",
            "لوح حشو",
        ],
    ),
    (
        "Tamponamento {} cm",
        [
            "Filler panel {} cm",
            "Panel de relleno {} cm",
            "Fileur {} cm",
            "Passleiste {} cm",
            "Доборна планка {} см",
            "Доборная планка {} см",
            "封板 {} cm",
            "لوح حشو {} سم",
        ],
    ),
    // Roofs (`newera_core::roof_gen`) and storeys (`newera_core::ops`).
    (
        "Telhado",
        [
            "Roof",
            "Tejado",
            "Toit",
            "Dach",
            "Дах",
            "Крыша",
            "屋顶",
            "السقف",
        ],
    ),
    (
        "Água do telhado",
        [
            "Roof plane",
            "Faldón",
            "Pan de toit",
            "Dachfläche",
            "Скат даху",
            "Скат крыши",
            "屋面坡",
            "منحدر السقف",
        ],
    ),
    (
        "Claraboia",
        [
            "Skylight",
            "Claraboya",
            "Fenêtre de toit",
            "Dachfenster",
            "Мансардне вікно",
            "Мансардное окно",
            "天窗",
            "كوة سقفية",
        ],
    ),
    (
        "{}º andar",
        [
            "Floor {}",
            "Planta {}",
            "Étage {}",
            "{}. Obergeschoss",
            "Поверх {}",
            "Этаж {}",
            "楼层 {}",
            "الطابق {}",
        ],
    ),
    // Rooms, as the demo and the agent name them.
    (
        "Suíte",
        [
            "Master bedroom",
            "Suite",
            "Suite parentale",
            "Elternschlafzimmer",
            "Спальня з ванною",
            "Спальня с ванной",
            "主卧",
            "جناح النوم",
        ],
    ),
    (
        "Estar",
        [
            "Living area",
            "Estar",
            "Séjour",
            "Wohnbereich",
            "Вітальня",
            "Гостиная",
            "起居室",
            "غرفة المعيشة",
        ],
    ),
    (
        "Jantar",
        [
            "Dining",
            "Comedor",
            "Salle à manger",
            "Essbereich",
            "Їдальня",
            "Столовая",
            "餐厅",
            "غرفة الطعام",
        ],
    ),
    (
        "Sala",
        [
            "Living room",
            "Sala",
            "Salon",
            "Wohnzimmer",
            "Вітальня",
            "Гостиная",
            "客厅",
            "الصالة",
        ],
    ),
    (
        "Galeria",
        [
            "Gallery",
            "Galería",
            "Galerie",
            "Galerie",
            "Галерея",
            "Галерея",
            "廊道",
            "الرواق",
        ],
    ),
    (
        "Copa",
        [
            "Breakfast nook",
            "Office",
            "Coin repas",
            "Frühstücksecke",
            "Буфетна",
            "Буфетная",
            "早餐区",
            "ركن الإفطار",
        ],
    ),
    (
        "Quarto de serviço",
        [
            "Staff room",
            "Cuarto de servicio",
            "Chambre de service",
            "Personalzimmer",
            "Кімната для персоналу",
            "Комната для персонала",
            "保姆房",
            "غرفة الخدم",
        ],
    ),
    (
        "Closet",
        [
            "Walk-in closet",
            "Vestidor",
            "Dressing",
            "Ankleidezimmer",
            "Гардеробна",
            "Гардеробная",
            "衣帽间",
            "غرفة الملابس",
        ],
    ),
    (
        "Banho",
        [
            "Bathroom",
            "Baño",
            "Salle de bain",
            "Badezimmer",
            "Ванна кімната",
            "Ванная",
            "浴室",
            "الحمّام",
        ],
    ),
    (
        "Banho social",
        [
            "Shared bathroom",
            "Baño común",
            "Salle de bain commune",
            "Familienbad",
            "Загальна ванна кімната",
            "Общая ванная",
            "公共卫生间",
            "الحمّام المشترك",
        ],
    ),
    (
        "Banho da suíte",
        [
            "En-suite bathroom",
            "Baño en suite",
            "Salle de bain attenante",
            "Bad en suite",
            "Ванна кімната при спальні",
            "Ванная при спальне",
            "主卧卫生间",
            "حمّام الجناح",
        ],
    ),
    (
        "Lavabo",
        [
            "Powder room",
            "Aseo",
            "Toilettes",
            "Gäste-WC",
            "Гостьовий санвузол",
            "Гостевой санузел",
            "客用卫生间",
            "حمّام الضيوف",
        ],
    ),
    (
        "Área de serviço",
        [
            "Utility room",
            "Cuarto de lavado",
            "Buanderie",
            "Hauswirtschaftsraum",
            "Господарська кімната",
            "Хозяйственная комната",
            "家务间",
            "غرفة الغسيل",
        ],
    ),
    (
        "Corredor",
        [
            "Hallway",
            "Pasillo",
            "Couloir",
            "Flur",
            "Коридор",
            "Коридор",
            "走廊",
            "الممر",
        ],
    ),
    (
        "Hall",
        [
            "Hall",
            "Recibidor",
            "Hall d'entrée",
            "Diele",
            "Хол",
            "Холл",
            "门厅",
            "الردهة",
        ],
    ),
    (
        "Entrada",
        [
            "Entrance",
            "Entrada",
            "Entrée",
            "Eingang",
            "Вхід",
            "Вход",
            "入口",
            "المدخل",
        ],
    ),
    (
        "Varanda",
        [
            "Balcony",
            "Balcón",
            "Balcon",
            "Balkon",
            "Балкон",
            "Балкон",
            "阳台",
            "الشرفة",
        ],
    ),
    (
        "Garagem",
        [
            "Garage",
            "Garaje",
            "Garage",
            "Garage",
            "Гараж",
            "Гараж",
            "车库",
            "المرآب",
        ],
    ),
    (
        "Despensa",
        [
            "Pantry",
            "Despensa",
            "Cellier",
            "Speisekammer",
            "Комора",
            "Кладовая",
            "储藏室",
            "المخزن",
        ],
    ),
    // The demo's passage, named for where it leads.
    (
        "Arco para a sala de jantar",
        [
            "Arch to the dining room",
            "Arco al comedor",
            "Arche vers la salle à manger",
            "Durchgang zum Esszimmer",
            "Арка до їдальні",
            "Арка в столовую",
            "通往餐厅的拱门",
            "قوس إلى غرفة الطعام",
        ],
    ),
];

/// How many names [`shown`] may look up for one name, the parts it tries
/// included. The longest name the program generates takes about ten; a
/// typed name built to look like many nested ones would otherwise send the
/// lookup down every way of splitting it, each frame the panel draws.
const LOOKUPS: u32 = 64;

/// `name` in `lang` when it is a label of the window, a catalog piece or a
/// name the program generates: one of [`NAMES`], one of them with numbers
/// or other names in its `{}`, names joined by ` — `, or any of these with a
/// number after it ("Quarto 2", "Fita de LED 3"). `None` for a name somebody
/// typed, which stays as typed, for Portuguese, which needs nothing, and for
/// a name that takes more than [`LOOKUPS`] lookups to read.
pub(super) fn shown(name: &str, lang: Lang) -> Option<String> {
    let mut budget = LOOKUPS;
    within(name, lang, &mut budget)
}

/// [`shown`], spending one of `budget` per name looked up, and giving up
/// when none is left.
fn within(name: &str, lang: Lang, budget: &mut u32) -> Option<String> {
    *budget = budget.checked_sub(1)?;
    if let Some(text) = super::translated(name, lang) {
        return Some(text.to_owned());
    }
    let column = column(lang)?;
    if let Some((_, row)) = NAMES.iter().find(|(pt, _)| *pt == name) {
        return Some(row[column].to_owned());
    }
    for (pattern, row) in NAMES.iter().filter(|(pt, _)| pt.contains("{}")) {
        let Some(slots) = slots(pattern, name) else {
            continue;
        };
        let filled: Option<Vec<String>> = slots
            .iter()
            .map(|slot| number(slot, lang).or_else(|| within(slot, lang, budget)))
            .collect();
        if let Some(filled) = filled {
            return Some(fill(row[column], &filled));
        }
    }
    if let Some((first, rest)) = name.split_once(" — ")
        && let Some(first) = within(first, lang, budget)
        && let Some(rest) = within(rest, lang, budget)
    {
        return Some(format!("{first} — {rest}"));
    }
    let (base, n) = name.rsplit_once(' ')?;
    let n = number(n, lang)?;
    Some(format!("{} {n}", within(base, lang, budget)?))
}

/// What fills each `{}` of `pattern` to make `name`, or `None` when `name`
/// is not made from it. Each `{}` takes what comes before the next literal
/// part of the pattern, and is never empty.
fn slots<'a>(pattern: &str, name: &'a str) -> Option<Vec<&'a str>> {
    let mut literals = pattern.split("{}");
    let mut rest = name.strip_prefix(literals.next()?)?;
    let literals: Vec<&str> = literals.collect();
    let mut found = Vec::with_capacity(literals.len());
    for (i, literal) in literals.iter().enumerate() {
        let (slot, after) = if i + 1 == literals.len() {
            (rest.strip_suffix(literal)?, "")
        } else if literal.is_empty() {
            return None;
        } else {
            let at = rest.find(literal)?;
            (&rest[..at], &rest[at + literal.len()..])
        };
        if slot.is_empty() {
            return None;
        }
        found.push(slot);
        rest = after;
    }
    Some(found)
}

/// `text` when it is a number the program wrote — `2`, `1.2` (the second
/// shelf of the first bay), `12,5` (cm) — with the decimal comma turned into
/// the point of the languages that write one.
fn number(text: &str, lang: Lang) -> Option<String> {
    let digits = |part: &str| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit());
    if !text.split(['.', ',']).all(digits) {
        return None;
    }
    Some(if lang.decimal_comma() {
        text.to_owned()
    } else {
        text.replace(',', ".")
    })
}

/// `template` with each `{}` replaced by the next of `parts`.
fn fill(template: &str, parts: &[String]) -> String {
    let mut text = String::new();
    let mut rest = template;
    for part in parts {
        let Some((before, after)) = rest.split_once("{}") else {
            break;
        };
        text.push_str(before);
        text.push_str(part);
        rest = after;
    }
    text.push_str(rest);
    text
}
