//! Simplified Chinese editor catalog, keyed by the original Portuguese text.
//!
//! Chinese has no plural: a count key (`one|many`) takes one form, and the
//! words `count` puts after a number carry their measure word (3 面墙).

#[allow(clippy::too_many_lines, clippy::match_same_arms)]
pub(super) fn translation(pt: &str) -> Option<&'static str> {
    Some(match pt {
        " · arco" => " · 弧",
        " (cópia)" => " (副本)",
        "Nova casa" => "新家",
        "Versão {}" => "版本 {}",
        "A tarefa termina sozinha em segundo plano; o resultado é descartado." => {
            "任务会在后台自行完成，其结果将被丢弃。"
        }
        "Abrindo imagens e modelos" => "正在打开图像和模型",
        "Abrindo projeto" => "正在打开项目",
        "Desenhando a planta" => "正在绘制平面图",
        "Exportando" => "正在导出",
        "Extraindo imagens e modelos" => "正在提取图像和模型",
        "Forçar e encerrar a espera" => "强制结束等待",
        "Gravando o projeto" => "正在写入项目",
        "Guardando imagens e modelos" => "正在存储图像和模型",
        "Importando modelo" => "正在导入模型",
        "Lendo o arquivo" => "正在读取文件",
        "Lendo o projeto" => "正在读取项目",
        "Montando o modelo 3D" => "正在构建 3D 模型",
        "Parando…" => "正在停止…",
        "Salvando projeto" => "正在保存项目",
        "Trabalhando…" => "处理中…",
        "⚠ Espera encerrada — a tarefa termina em segundo plano." => {
            "⚠ 已停止等待——任务将在后台完成。"
        }
        "Ajustar ao telhado" => "贴合屋顶",
        "Código de obras" => "建筑规范",
        "Embutir peça no móvel selecionado" => "将部件嵌入所选木作",
        "Embutido:" => "已嵌入：",
        "Armários na parede" => "墙上橱柜",
        "Armários na parede…" => "墙上橱柜…",
        "Lista de corte…" => "下料单…",
        "Lista de corte" => "下料单",
        "Nenhuma marcenaria neste pavimento: crie armários (Planta → Armários na parede…) ou desenhe um grupo com chapas." => {
            "此楼层没有木作：请创建橱柜（平面图 → 墙上橱柜…）或绘制一组板材。"
        }
        "{} peça de marcenaria|{} peças de marcenaria" => "{} 件木作",
        "{} grupo desenhado|{} grupos desenhados" => "{} 个绘制的组",
        "{} e {}." => "{} 和 {}。",
        "Salvar como" => "另存为",
        "CSV: a tabela para a planilha ou o serviço de corte. DXF e SVG: as peças dispostas nas chapas, para a seccionadora ou o CNC." => {
            "CSV：用于电子表格或开料服务的表格。DXF 和 SVG：排布在板材上的部件，用于裁板锯或 CNC。"
        }
        "Chapa da marcenaria" => "木作板材",
        "Serra" => "锯缝",
        "Refilo por lado" => "每边修边",
        "{}: {}" => "{}：{}",
        "Instalações" => "安装",
        "Quantitativos…" => "工程量…",
        "Papel de parede" => "墙纸",
        "Nenhuma parede para revestir: marque os cômodos acima." => {
            "没有要铺贴的墙：请勾选上方的房间。"
        }
        "Salvar plano de corte (CSV)" => "保存裁切方案（CSV）",
        "Nenhum cômodo neste pavimento." => "此楼层没有房间。",
        "Rolo" => "卷",
        "Estampa" => "图案",
        "Sem encaixe" => "无对花",
        "Encaixe reto" => "平行对花",
        "Encaixe desencontrado" => "错位对花",
        "Rapport" => "花距",
        "Sobra para corte" => "裁切余量",
        "Faixa livre sob o teto" => "天花板下留白",
        "Rolos de reserva" => "备用卷数",
        "Revestir atrás da marcenaria" => "铺贴到木作后面",
        "Revestir entre os armários da cozinha" => "铺贴到厨房橱柜之间",
        "{} rolo|{} rolos" => "{} 卷",
        "{} m² de parede, {} m² de papel, {}% de perda." => "墙面 {} m²，墙纸 {} m²，损耗 {}%。",
        "Sem perda nenhuma seriam {}." => "零损耗时为 {}。",
        "Parede curva não medida: {} em {}" => "未测量的弧形墙：{}，位于 {}",
        "Cômodo" => "房间",
        "Parede" => "墙",
        "Faixas" => "幅",
        "Plano de corte" => "裁切方案",
        "Rolo {}: {} cm usados" => "第 {} 卷：已用 {} cm",
        "da sobra" => "取自余料",
        "Portas, janelas e marcenaria descontadas; os pedaços acima e abaixo das janelas saem das sobras dos rolos." => {
            "已扣除门、窗和木作；窗户上下方的小块取自各卷余料。"
        }
        "Plano de corte salvo em {}" => "裁切方案已保存至 {}",
        "Parede norte" => "北墙",
        "Parede leste" => "东墙",
        "Parede sul" => "南墙",
        "Parede oeste" => "西墙",
        "Teto tensionado" => "软膜天花",
        "Anel Ø {} cm para spot" => "射灯开孔环 Ø {} cm",
        "Base {}×{} cm para painel" => "面板灯底座 {}×{} cm",
        "Base com gancho para pendente ou plafon" => "吊灯或吸顶灯挂钩底座",
        "Filme" => "软膜",
        "Barras de perfil de {} cm" => "{} cm 型材",
        "Inserto de acabamento" => "装饰嵌条",
        "Fixações do perfil" => "型材固定件",
        "Cantos internos" => "内角",
        "Cantos externos" => "外角",
        "Passagens de tubo" => "管道穿孔",
        "Largura do filme" => "软膜宽度",
        "Barra de perfil" => "型材",
        "Rebaixo mínimo" => "最小下吊",
        "Nenhum teto para calcular: marque os cômodos acima." => {
            "没有可计算的天花：请勾选上方的房间。"
        }
        "Salvar lista de compras (CSV)" => "保存购物清单（CSV）",
        "{} m² de teto" => "天花 {} m²",
        "{} m² de filme, {} m de emendas, {} m de perfil e inserto." => {
            "软膜 {} m²，接缝 {} m，型材和嵌条 {} m。"
        }
        "{} de {} cm (sem perda seriam {}), {} fixações, {} cantos internos e {} externos." => {
            "{}，每根 {} cm（零损耗为 {}），固定件 {} 个，内角 {} 个，外角 {} 个。"
        }
        "{} barra|{} barras" => "{} 根",
        "Perímetro" => "周长",
        "Panos de filme" => "软膜块",
        "Emendas" => "接缝",
        "Rebaixo" => "下吊",
        "Altura final" => "完成高度",
        "Plataformas para as luminárias" => "灯具安装平台",
        "{} tubo atravessa o teto|{} tubos atravessam o teto" => "{} 根管道穿过天花",
        "{}: teto inclinado, área medida na inclinação." => "{}：斜天花，面积按斜面测量。",
        "O rebaixo cresce onde há spots embutidos (7 cm) ou painéis (6 cm). Os panos seguem a direção com menos emendas." => {
            "嵌入式射灯（7 cm）或面板灯（6 cm）处下吊加大。软膜沿接缝最少的方向铺设。"
        }
        "Lista salva em {}" => "清单已保存至 {}",
        "Guarnições e batentes" => "门套线与门框",
        "Nenhuma porta nos cômodos marcados." => "所勾选的房间中没有门。",
        "Canto da guarnição" => "门套线转角",
        "Cortado a 45°" => "45° 斜切",
        "Travessa sobre os montantes" => "横档压在立档上",
        "Recuo da guarnição" => "门套线退边",
        "Profundidade do batente" => "门框深度",
        "Aumentos de batente" => "门框加宽板",
        "Incluir vãos sem porta" => "包括无门的门洞",
        "{} porta|{} portas" => "{} 扇门",
        "Guarnições: {} de {} cm." => "门套线：{}，长 {} cm。",
        "Aumentos de batente de {} cm: {} de {} cm." => "{} cm 宽门框加宽板：{}，长 {} cm。",
        "Peça de {} cm maior que a barra: compre barras mais longas." => {
            "{} cm 的部件超过所售长度：请购买更长的型材。"
        }
        "Vão" => "洞口",
        "Lados" => "侧",
        "Aumento" => "加宽板",
        "Cada lado da parede com um cômodo desenhado leva guarnição; o aumento de batente cobre o que a parede tem além do batente." => {
            "墙体每一侧若绘有房间就装门套线；门框加宽板覆盖墙体超出门框的部分。"
        }
        "Guarnições de {} cm" => "门套线，长 {} cm",
        "Aumentos de batente de {} × {} cm" => "门框加宽板 {} × {} cm",
        "Cortinas e persianas" => "窗帘与百叶帘",
        "Nenhuma janela nos cômodos marcados." => "所勾选的房间中没有窗。",
        "Varão de {} cm" => "窗帘杆 {} cm",
        "Suportes do varão" => "窗帘杆支架",
        "Tecido da cortina" => "窗帘布",
        "Voal" => "纱帘",
        "Fita franzidora" => "褶皱带",
        "Ganchos" => "挂钩",
        "Persiana {} × {} cm" => "百叶帘 {} × {} cm",
        "franzido" => "褶皱倍数",
        "Cortinas" => "窗帘",
        "Persianas" => "百叶帘",
        "Varão" => "窗帘杆",
        "No teto" => "顶装",
        "Acima da janela" => "窗上方",
        "passa" => "超出",
        "Cortina até" => "窗帘长至",
        "O piso" => "地面",
        "Abaixo do peitoril" => "窗台下方",
        "Persiana sobre o vão" => "百叶帘装在洞口上",
        "{} janela|{} janelas" => "{} 扇窗",
        "Varões: {}; {} suportes." => "窗帘杆：{}；支架 {} 个。",
        "Tecido: {} m de cortina, {} m de voal. Fita: {} m, {} ganchos." => {
            "布料：窗帘 {} m，纱帘 {} m。褶皱带：{} m，挂钩 {} 个。"
        }
        "Persianas: {}." => "百叶帘：{}。",
        "Queda" => "帘长",
        "Cortina" => "窗帘",
        "Persiana" => "百叶帘",
        "O varão passa da janela dos dois lados, sem passar da parede. Tecido mais largo que a queda é cortado no comprimento, como o voal; o mais estreito, em panos da altura, com barra e bainha." => {
            "窗帘杆两侧均超出窗户，但不超出墙面。幅宽大于帘长的布料沿长度方向裁切，如纱帘；较窄的布料按帘长分幅裁切，含帘头和底边。"
        }
        "Nada para pintar: marque os cômodos e as paredes ou os tetos acima." => {
            "没有可涂刷的：请勾选上方的房间以及墙面或天花。"
        }
        "demãos" => "遍",
        "Tetos" => "天花",
        "Fundo preparador" => "底漆",
        "Paredes a partir de" => "墙面涂刷起点",
        "Perda" => "损耗",
        "Pintar os requadros" => "涂刷窗洞侧边",
        "Pintar atrás da marcenaria" => "涂刷木作后方",
        "{} m² de parede e {} m² de teto" => "墙面 {} m²，天花 {} m²",
        "Tinta de parede: {} l: {}." => "墙面漆：{} l：{}。",
        "Tinta de teto: {} l: {}." => "天花漆：{} l：{}。",
        "Fundo preparador: {} l: {}." => "底漆：{} l：{}。",
        "Requadros" => "窗洞侧边",
        "Portas, janelas, vãos e marcenaria descontados; os requadros das janelas do lado do cômodo somados. Paredes de banheiros e lavanderias ficam para o azulejo. As latas são a combinação que sobra menos." => {
            "已扣除门、窗、门洞和木作；已计入房间一侧的窗洞侧边。卫生间和洗衣房的墙面留给瓷砖。漆桶按余量最少的组合计算。"
        }
        "Tinta de parede, lata de {} l" => "墙面漆，{} l 装",
        "Tinta de teto, lata de {} l" => "天花漆，{} l 装",
        "Fundo preparador, lata de {} l" => "底漆，{} l 装",
        "Contrapiso e concreto" => "找平层与混凝土",
        "Concreto" => "混凝土",
        "Lajes" => "楼板",
        "Pilares e sapatas" => "柱与基础",
        "Vigas de concreto" => "混凝土梁",
        "Contrapiso" => "找平层",
        "Mistura" => "配料",
        "Pronta em sacos" => "袋装预拌料",
        "Cimento e areia na obra" => "现场配水泥和砂",
        "Consumo e saco" => "用量与袋重",
        "Traço e saco de cimento" => "配合比与水泥袋重",
        "Tela no contrapiso" => "找平层加钢丝网",
        "Laje" => "楼板",
        "Viga" => "梁",
        "Contrapiso pronto, saco de {} kg" => "预拌找平料，{} kg 袋",
        "Cimento, saco de {} kg" => "水泥，{} kg 袋",
        "Areia" => "砂",
        "Lona plástica" => "塑料薄膜",
        "Fita de borda" => "边缘条",
        "Tela" => "钢丝网",
        "Cimento para concreto, saco de {} kg" => "混凝土用水泥，{} kg 袋",
        "Areia para concreto" => "混凝土用砂",
        "Brita" => "碎石",
        "Aço (estimativa)" => "钢筋（估算）",
        "Contrapiso: {} m², {} m³" => "找平层：{} m²，{} m³",
        "Mistura pronta: {} kg, {} sacos de {} kg." => "预拌料：{} kg，{} 袋（每袋 {} kg）。",
        "Cimento: {} kg, {} sacos de {} kg; areia: {} m³." => {
            "水泥：{} kg，{} 袋（每袋 {} kg）；砂：{} m³。"
        }
        "Lona plástica: {} m². Fita de borda: {} m." => "塑料薄膜：{} m²。边缘条：{} m。",
        "Tela: {} m²." => "钢丝网：{} m²。",
        "Concreto: {} m³" => "混凝土：{} m³",
        "Elemento" => "构件",
        "Quantidade" => "数量",
        "Volume" => "体积",
        "Na obra (1:2:3): {} sacos de cimento de {} kg, {} m³ de areia, {} m³ de brita, {} l de água." => {
            "现场搅拌（1:2:3）：{} 袋 {} kg 水泥，{} m³ 砂，{} m³ 碎石，{} l 水。"
        }
        "Aço: cerca de {} kg." => "钢筋：约 {} kg。",
        "Contrapiso sobre o piso de cada cômodo dentro das paredes. Concreto das lajes de cada pavimento até a face externa das paredes, dos pilares e sapatas desenhados e, se marcadas, das vigas. O aço é a taxa usual de cada elemento: confirme com o projeto estrutural." => {
            "找平层铺在各房间墙内的地面上。混凝土包括各楼层楼板（至墙体外侧面）、所绘制的柱和基础，以及勾选时的梁。钢筋按各构件的常用含钢量估算：请与结构设计核对。"
        }
        "Alvenaria" => "砌体",
        "Nenhuma parede para assentar." => "没有可砌筑的墙。",
        "Argamassa de assentamento, saco de {} kg" => "砌筑砂浆，{} kg 袋",
        "Vergas e contravergas" => "过梁与窗台梁",
        "Drywall" => "石膏板隔墙",
        "Vidro" => "玻璃",
        "Madeira" => "木材",
        "Reboco das duas faces" => "两面抹灰",
        "Argamassa" => "砂浆",
        "Vergas passam do vão" => "过梁超出洞口",
        "{} m² de alvenaria" => "砌体 {} m²",
        "{}: {} m², {} peças." => "{}：{} m²，{} 块。",
        "Argamassa: {} m³, {} kg, {} sacos de {} kg." => {
            "砂浆：{} m³，{} kg，{} 袋（每袋 {} kg）。"
        }
        "Vergas e contravergas: {} m em {} peças." => "过梁与窗台梁：{} m，共 {} 根。",
        "Não assentadas: {} m² de {}." => "未砌筑：{} m² {}。",
        "Tijolo ou bloco" => "砖或砌块",
        "Peças" => "块数",
        "Paredes pela linha de centro e altura média, menos portas, janelas e vãos. * Parede sem tipo: tijolo cerâmico pela espessura do núcleo, sem o reboco. Vergas e contravergas passam do vão dos dois lados." => {
            "墙体按中心线和平均高度计算，扣除门、窗和门洞。* 未设置构造的墙：按核心厚度计为黏土砖，不含抹灰。过梁与窗台梁两侧均超出洞口。"
        }
        "Resumo" => "汇总",
        "Papel de parede, rolo de {} × {} cm" => "墙纸，{} × {} cm 一卷",
        "Cada contagem segue as escolhas e os cômodos marcados na sua aba." => {
            "各项计数按各自标签页中的选项和勾选的房间计算。"
        }
        "Salvar lista completa (CSV)" => "保存完整清单（CSV）",
        "Nada para comprar ainda: marque os cômodos nas abas." => {
            "暂无需购买：请在各标签页中勾选房间。"
        }
        "Rodapé" => "踢脚线",
        "Nenhum rodapé para calcular: marque os cômodos acima." => {
            "没有可计算的踢脚线：请勾选上方的房间。"
        }
        "Sistema" => "系统",
        "Com peças de encaixe" => "使用配套连接件",
        "Cortado a 45° e colado" => "45° 斜切后粘接",
        "Barra de rodapé" => "踢脚线长度",
        "Altura e espessura" => "高度与厚度",
        "Guarnição da porta" => "门套线",
        "Passar atrás da marcenaria" => "延伸到木作后面",
        "{} m de rodapé" => "踢脚线 {} m",
        "{} de {} cm (sem perda seriam {})." => "{}，每根 {} cm（零损耗为 {}）。",
        "Cantos internos: {}, externos: {}. Junções: {}, {} atrás de móveis." => {
            "内角：{}，外角：{}。接头：{}，其中 {} 个在家具后面。"
        }
        "Terminais: {} esquerdos e {} direitos. Fixações: {}." => {
            "端盖：左 {} 个，右 {} 个。固定件：{}。"
        }
        "Tubos de cola: {}." => "胶管：{}。",
        "Portas" => "门",
        "Peças fixas" => "固定构件",
        "Junções" => "接头",
        "O rodapé para nas guarnições das portas e nas peças fixas no piso (marcenaria, lava-louças, banheira, escada) e passa atrás dos móveis soltos, onde ficam as junções. Em vãos sem porta, contorna o requadro." => {
            "踢脚线止于门套线和固定在地面的构件（木作、洗碗机、浴缸、楼梯），并从活动家具后面穿过，接头设在那里。在无门的门洞处，踢脚线绕过洞口侧边。"
        }
        "Barras de rodapé de {} cm" => "{} cm 踢脚线",
        "Conectores" => "连接件",
        "Terminais esquerdos" => "左端盖",
        "Terminais direitos" => "右端盖",
        "Fixações" => "固定件",
        "Tubos de cola" => "胶管",
        "Pisos e azulejos" => "地砖与墙砖",
        "Nada para revestir: marque os cômodos e o piso ou as paredes acima." => {
            "没有可铺贴的：请勾选上方的房间以及地面或墙面。"
        }
        "m² por caixa" => "每箱 m²",
        "Azulejo" => "墙砖",
        "Junta" => "砖缝",
        "Paginação" => "铺贴方式",
        "Reserva para quebras" => "损耗备量",
        "Revestir sob e atrás da marcenaria" => "铺贴到木作下方和后方",
        "Revestir sob e atrás da banheira" => "铺贴到浴缸下方和后方",
        "Impermeabilizar as áreas molhadas" => "湿区防水",
        "{}: {} m², {} inteiras e {} recortes: {} peças, {} com a reserva" => {
            "{}：{} m²，整砖 {} 块，切砖 {} 块：共 {} 块，含备量 {} 块"
        }
        "{} caixa|{} caixas" => "{} 箱",
        "Argamassa: {} ({} kg). Rejunte: {} ({} kg). Espaçadores: cerca de {}." => {
            "瓷砖胶：{}（{} kg）。填缝剂：{}（{} kg）。十字卡：约 {}。"
        }
        "{} saco|{} sacos" => "{} 袋",
        "{} embalagem|{} embalagens" => "{} 包",
        "Impermeabilização: {} m²." => "防水：{} m²。",
        "Superfície" => "表面",
        "Recortes" => "切砖",
        "Recortes saem das sobras de outras peças quando cabem. Sem piso sob a banheira e a marcenaria, sem azulejo atrás da banheira abaixo da borda: lá vai só a impermeabilização." => {
            "切砖在尺寸合适时取自其他瓷砖的余料。浴缸和木作下方不铺地砖，浴缸边沿以下的后方不铺墙砖：那里只做防水。"
        }
        "Caixas de {} m²" => "每箱 {} m²",
        "Argamassa, sacos de {} kg" => "瓷砖胶，{} kg 袋",
        "Rejunte, embalagens de {} kg" => "填缝剂，{} kg 包",
        "Espaçadores" => "十字卡",
        "Impermeabilização" => "防水",
        "Conforme o cômodo" => "按房间",
        "Até o teto" => "铺到天花",
        "Só entre os armários" => "仅橱柜之间",
        "Nenhuma" => "无",
        "Reta" => "直铺",
        "Amarrada" => "错缝",
        "Diagonal" => "斜铺",
        "O que gastar menos" => "最省料",
        "Canto" => "转角",
        "Peças inteiras" => "整砖",
        "{} peça|{} peças" => "{} 件",
        "{} chapa|{} chapas" => "{} 张板",
        "Maior que a chapa, prever emenda ou chapa maior: {}" => {
            "超出板材尺寸，需拼接或使用更大的板材：{}"
        }
        "Nome da peça" => "部件名称",
        "Qtd" => "数量",
        "Comprimento × largura" => "长 × 宽",
        "Fita" => "封边",
        "Ferragens" => "五金",
        "Fora da lista, não é chapa: {}" => "未列入，非板材：{}",
        "Lista de corte salva em {}" => "下料单已保存至 {}",
        "Chapa da caixa" => "柜体板材",
        "Chapa das frentes" => "门板板材",
        "a mesma da caixa" => "同柜体",
        "Portas basculantes (abrem para cima)" => "上翻门（向上开启）",
        "Balcões" => "地柜",
        "Aéreos" => "吊柜",
        "Entre a norma e a lei do município, prevalece o mais restritivo." => {
            "在标准与当地法规之间，以更严格者为准。"
        }
        "Fontes desta revisão:" => "本次审查依据：",
        "Não informado" => "未设置",
        "Referências brasileiras onde existe norma; áreas e janelas variam com o código de obras do município." => {
            "有标准处采用巴西标准；面积和窗户要求因各市建筑规范而异。"
        }
        "Torres / guarda-roupa" => "高柜 / 衣柜",
        "Pia centrada em" => "水槽中心位于",
        "Cooktop centrado em" => "灶台中心位于",
        "descreve" => "描述",
        "do início da parede" => "距墙起点",
        "Bancada de pedra por cima" => "顶部加石材台面",
        "Frentes" => "柜门面板",
        "Gaveteiros" => "抽屉柜",
        "automático" => "自动",
        "Mede o trecho livre entre cantos, portas, janelas e eletrodomésticos e divide em módulos sem sobras; substitui os armários que já estão nessa parede." => {
            "测量墙角、门、窗和电器之间的空余长度，并分成无余料的模块；会替换该墙上已有的橱柜。"
        }
        "Pré-visualizar" => "预览",
        "Criar armários" => "生成橱柜",
        "Criado (Ctrl+Z desfaz):" => "已生成（Ctrl+Z 撤销）：",
        "Prévia:" => "预览：",
        "doutrina" => "规范",
        "mede" => "测量",
        "obriga" => "强制",
        "portas" => "柜门",
        "gaveteiro" => "抽屉柜",
        "porta-temperos" => "调味拉篮",
        "canto cego" => "盲角",
        "cabideiro" => "挂衣杆",
        "referencia" => "参考",
        "sobre a geladeira" => "冰箱上方",
        "pia" => "水槽",
        "tamponamento" => "封板",
        "bancada" => "台面",
        "Ergonomia" => "人体工学",
        "Ergonomia…" => "人体工学…",
        "Moradores" => "居住者",
        "Crianças" => "儿童",
        "Idosos" => "老人",
        "Altura de quem cozinha" => "做饭者身高",
        "Alguém usa cadeira de rodas (NBR 9050)" => "有人使用轮椅（NBR 9050）",
        "Incluir elétrica na nota" => "评分包含电气",
        "Incluir hidráulica na nota" => "评分包含给排水",
        "Pendências fora do escopo continuam visíveis. A nota não certifica o projeto." => {
            "评分范围外的问题仍会显示。评分不代表项目认证。"
        }
        "Fora do escopo da nota" => "不计入评分",
        "nota de habitabilidade" => "宜居评分",
        "lugares para dormir" => "个床位",
        "banheiros" => "个卫生间",
        "à mesa" => "餐桌座位",
        "na sala" => "客厅座位",
        "de guarda-roupa" => "衣柜",
        "Nada a apontar para esses moradores." => "对这些居住者没有问题。",
        "Selecionar na planta" => "在平面图中选择",
        "Aplicar correção" => "应用修正",
        "Correção aplicada (Ctrl+Z desfaz)." => "已应用修正（Ctrl+Z 撤销）。",
        "Referências: NBR 9050, NBR 15575-1 e IBGE; áreas e janelas variam com o código de obras do município." => {
            "参考：NBR 9050、NBR 15575-1 和 IBGE；面积和窗户要求因所在城市的建筑规范而异。"
        }
        " · luz" => " · 灯光",
        "(cópia)" => "（副本）",
        "Abrir" => "打开",
        "Abrir (Ctrl+O)" => "打开（Ctrl+O）",
        "Abrir link" => "打开链接",
        "Abrir…" => "打开…",
        "Adicionar texto" => "添加文字",
        "Adicionar um andar acima do mais alto" => "在最高楼层上方添加楼层",
        "Afastamento" => "偏移",
        "Afastar (Ctrl -)" => "缩小（Ctrl -）",
        "Ajuda" => "帮助",
        "Sobre o 3D New Era AI" => "关于 3D New Era AI",
        "Editor de casas, plantas e interiores com IA." => "借助 AI 设计住宅、平面图和室内空间。",
        "MIT ou Apache 2.0, à sua escolha." => "MIT 或 Apache 2.0，可任选其一。",
        "Site do projeto" => "项目网站",
        "Código-fonte" => "源代码",
        "Licenças e créditos" => "许可证与致谢",
        "Contribuidores" => "贡献者",
        "Copiar versão" => "复制版本",
        "Quadro de cargas e NBR 5410" => "负荷表与 NBR 5410",
        "Nenhum circuito: atribua os pontos a circuitos (MCP electrical assign)." => {
            "没有回路：请将点位分配到回路（MCP electrical assign）。"
        }
        "Circuito" => "回路",
        "Pontos" => "点位",
        "VA" => "VA",
        "V" => "V",
        "A" => "A",
        "Fio mm²" => "导线 mm²",
        "Disjuntor" => "断路器",
        "DR" => "漏电保护器",
        "Total instalado:" => "总装机容量：",
        "Nada a apontar." => "没有问题。",
        "Camadas" => "图层",
        "Iluminação" => "照明",
        "Eletrodomésticos" => "电器",
        "Marcenaria" => "木作",
        "Mostrar ou esconder na planta e no 3D" => "在平面图和 3D 中显示或隐藏",
        "Mostrar tudo no 3D" => "在 3D 中全部显示",
        "Ligado, o 3D mostra a obra inteira; desligado, esconde o que a planta esconde" => {
            "开启时，3D 显示整个建筑；关闭时，隐藏平面图中隐藏的内容"
        }
        "Enviar relatórios de erro" => "发送错误报告",
        "Falhas e notas de uso vão para os desenvolvedores, sem o seu projeto, sem IP e sem nome da máquina." => {
            "崩溃和使用信息会发送给开发者，不包含你的项目、IP 或计算机名称。"
        }
        "Ajustes…" => "设置…",
        "Alinhamento" => "对齐",
        "Altura" => "高度",
        "Andar" => "楼层",
        "Aproximar (Ctrl +)" => "放大（Ctrl +）",
        "Apoiar o projeto" => "支持本项目",
        "Apoiar no Buy Me a Coffee" => "在 Buy Me a Coffee 上支持",
        "Abrir o GitHub" => "打开 GitHub",
        "Agora não" => "以后再说",
        "Nova versão {} disponível" => "新版本 {} 可用",
        "Muita gente usa o 3D New Era AI todos os dias, mas quase ninguém apoia o projeto." => {
            "每天有很多人在使用 3D New Era AI，但几乎没有人支持这个项目。"
        }
        "As IAs que usam a ferramenta enviam sozinhas relatos de problemas e sugestões de melhoria, e eles chegam em grande número. Quero corrigir todos, mas me falta tempo e dinheiro para pagar as ferramentas de IA e os tokens que esse trabalho exige." => {
            "使用本工具的 AI 会自动发送问题报告和改进建议，而且数量很多。我想把它们全部修复，但缺少时间，也缺少支付这项工作所需的 AI 工具和 token 的资金。"
        }
        "Se a ferramenta é útil para você, considere apoiar no Buy Me a Coffee." => {
            "如果本工具对你有用，请考虑在 Buy Me a Coffee 上支持我们。"
        }
        "Também dá para ajudar com código: abra issues e pull requests no GitHub. Todos serão avaliados, e o que for aceito entra na próxima versão." => {
            "你也可以贡献代码：在 GitHub 上提交 issue 和 pull request。每一个都会被审阅，被接受的内容会进入下一个版本。"
        }
        "Arco" => "弧线",
        "Arquitetura" => "建筑",
        "Arquivo" => "文件",
        "Arraste para mover a vista" => "拖动以移动视图",
        "Arraste: girar · Shift/botão do meio: mover · Scroll: zoom · F: enquadrar" => {
            "拖动：旋转 · Shift/中键：平移 · 滚轮：缩放 · F：适配视图"
        }
        "Atalhos e ferramentas" => "快捷键与工具",
        "Automático (símbolos e vista de cima dos modelos)" => "自动（符号，模型使用顶视图）",
        "Autor" => "作者",
        "Boa" => "良好",
        "Buscar: cama, janela, sofá…" => "搜索：床、窗、沙发…",
        "Calibrar e posicionar" => "校准并放置",
        "Calibrar escala da imagem" => "校准图像比例",
        "Cancelar" => "取消",
        "Casa e bússola" => "住宅与指南针",
        "Casa e bússola…" => "住宅与指南针…",
        "Catálogo" => "目录",
        "Catálogo de origem" => "来源目录",
        "Centro" => "中心",
        "Centro (x, y)" => "中心 (x, y)",
        "Clique dois pontos de medida conhecida · arraste para posicionar a imagem" => {
            "点击已知距离的两个点 · 拖动以放置图像"
        }
        "Clique e depois clique na planta para posicionar" => "点击，然后在平面图上点击以放置",
        "Clique encadeia paredes · digite o comprimento + Enter · Shift desliga o ímã · duplo clique encerra" => {
            "点击连续绘制墙 · 输入长度 + Enter · Shift 关闭吸附 · 双击结束"
        }
        "Clique início e fim, mova para afastar e clique · duplo clique numa parede cota a parede" => {
            "点击起点和终点，移动以偏移后点击 · 双击墙可标注该墙"
        }
        "Clique onde o texto deve ficar" => "点击放置文字的位置",
        "Clique os cantos e duplo clique fecha · duplo clique dentro de paredes detecta o cômodo" => {
            "点击各个角点，双击闭合 · 在墙内双击可识别房间"
        }
        "Clique os pontos e duplo clique encerra · na Elétrica/Hidráulica a linha vira eletroduto/tubulação" => {
            "点击各点，双击结束 · 在电气/给排水中，线条变为线管/管道"
        }
        "Clique para posicionar · portas e janelas encaixam na parede mais próxima · Esc cancela" => {
            "点击放置 · 门窗会吸附到最近的墙 · Esc 取消"
        }
        "Clique seleciona · Ctrl+clique soma · arraste move · alças editam · duplo clique modifica" => {
            "点击选择 · Ctrl+点击加选 · 拖动移动 · 拖动手柄编辑 · 双击修改"
        }
        "Colar" => "粘贴",
        "Comece desenhando paredes (W), importe uma planta como imagem de fundo, ou peça para a IA via MCP." => {
            "开始绘制墙（W），导入平面图作为背景图像，或通过 MCP 让 AI 来完成。"
        }
        "Comparar" => "比较",
        "Comparar as versões" => "比较各版本",
        "Comparar versões" => "比较版本",
        "Comprimento" => "长度",
        "Comprimento exato da parede sendo desenhada" => "正在绘制的墙的精确长度",
        "Contorno" => "轮廓",
        "Contínuo" => "实线",
        "Copiar" => "复制",
        "Copiar · Recortar · Colar · Duplicar" => "复制 · 剪切 · 粘贴 · 创建副本",
        "Cor" => "颜色",
        "Cotar paredes selecionadas" => "标注所选墙",
        "Cotas automáticas (engenharia)" => "自动标注（工程）",
        "Criar cotas" => "创建标注",
        "Criar cômodos" => "创建房间",
        "Criar foto" => "生成照片",
        "Criar foto…" => "生成照片…",
        "Criar vídeo" => "生成视频",
        "Criar vídeo…" => "生成视频…",
        "Pontos do caminho" => "路径点",
        "Adicionar ponto atual" => "添加当前点",
        "Ative o visitante na vista 3D" => "请在 3D 视图中开启漫游者",
        "Órbita aérea" => "空中环绕",
        "Limpar" => "清除",
        "Quadros por segundo" => "帧率",
        "Velocidade" => "速度",
        "Gerar vídeo…" => "渲染视频…",
        "Vídeo salvo em" => "视频已保存到",
        "quadros" => "帧",
        "Sol pela bússola e hora" => "按指南针和时间设置太阳",
        "Vista 3D" => "3D 视图",
        "Mostrar em 3D" => "在 3D 中显示",
        "Inclinação" => "倾斜",
        "Deitado" => "平放",
        "Em pé" => "竖立",
        "Editor no navegador" => "网页版编辑器",
        "Disponível no aplicativo para desktop." => "仅在桌面版应用中可用。",
        "No navegador, exporte em .glb." => "在浏览器中，请导出为 .glb。",
        "Nenhum plugin instalado" => "未安装插件",
        "Pastas" => "文件夹",
        "Preferências" => "偏好设置",
        "Preferências…" => "偏好设置…",
        "Relatórios" => "报告",
        "NEWERA_LIBRARY e NEWERA_PLUGINS, ao abrir o programa, trocam essas pastas." => {
            "程序启动时设置 NEWERA_LIBRARY 和 NEWERA_PLUGINS 可更改这些文件夹。"
        }
        "Rodando" => "运行中",
        "concluído" => "已完成",
        "Acompanha as paredes" => "跟随墙",
        "O contorno é detectado pelas paredes e divisores e se ajusta quando eles mudam" => {
            "轮廓根据墙和分隔线自动识别，并随其变化而调整"
        }
        "Ambientes" => "房间",
        "Divisor de ambiente" => "房间分隔线",
        "Separa ambientes sem parede (ex.: sala e jantar integrados)" => {
            "在没有墙的地方分隔房间（如开放式客餐厅）"
        }
        "Escala vertical" => "垂直比例",
        "Diferente" => "不同",
        "Criar paredes" => "创建墙",
        "Curva suave" => "平滑曲线",
        "Cômodos" => "房间",
        "Da sua biblioteca de modelos. Clique para pôr no centro da planta" => {
            "来自你的模型库。点击放到平面图中央"
        }
        "Descartar" => "放弃",
        "Descrição" => "描述",
        "Desenhar linhas" => "绘制线条",
        "Desfazer" => "撤销",
        "Desfazer (Ctrl+Z)" => "撤销（Ctrl+Z）",
        "Desfazer · Refazer (inclusive o que a IA fez)" => "撤销 · 重做（包括 AI 所做的操作）",
        "Desliga o ímã (ângulos de 15°, pontos e grade)" => "关闭吸附（15° 角、点和网格）",
        "Detalhes: marca, modelo e link" => "详情：品牌、型号和链接",
        "Digitar número + Enter" => "输入数字 + Enter",
        "Direita" => "右",
        "Disco" => "圆盘",
        "Distância real" => "实际距离",
        "Dividir parede ao meio" => "将墙从中间拆分",
        "Diâmetro" => "直径",
        "Dobradiça à direita" => "铰链在右侧",
        "Duplicar" => "创建副本",
        "Duplicar versão atual" => "复制当前版本",
        "Duplicar versão · Próxima versão (guias)" => "复制版本 · 下一个版本（标签页）",
        "Duplo clique" => "双击",
        "Editar" => "编辑",
        "Editar andar…" => "编辑楼层…",
        "Elevação" => "标高",
        "Elevação do piso" => "地面标高",
        "Elétrica" => "电气",
        "Elétrica (tomadas, luz, cabos)" => "电气（插座、灯具、线缆）",
        "Encerra paredes · fecha/detecta cômodo · cota parede · modifica" => {
            "结束墙 · 闭合/识别房间 · 标注墙 · 修改"
        }
        "Enquadrar (Ctrl+0)" => "适配视图（Ctrl+0）",
        "Enquadrar 3D" => "适配 3D 视图",
        "Enquadrar planta" => "适配平面图",
        "Escala" => "比例",
        "Escala calibrada. Arraste para posicionar a imagem ou troque de ferramenta." => {
            "比例已校准。拖动以放置图像，或切换工具。"
        }
        "Espelhado" => "镜像",
        "Espessura" => "厚度",
        "Espessura da laje" => "楼板厚度",
        "Esquerda" => "左",
        "Esta versão e o histórico dela serão removidos do projeto." => {
            "此版本及其历史记录将从项目中删除。"
        }
        "Estilo" => "样式",
        "Excluir" => "删除",
        "Excluir andar" => "删除楼层",
        "Exibir" => "显示",
        "Exportar 3D" => "导出 3D",
        "Exportar planta" => "导出平面图",
        "Fechada" => "闭合",
        "Fechar" => "关闭",
        "Fechar versão" => "关闭版本",
        "Fim" => "终点",
        "Fim (x, y)" => "终点 (x, y)",
        "Grupo" => "组",
        "Hidráulica" => "给排水",
        "Hora do dia" => "时间",
        "Imagem" => "图像",
        "Imagem de fundo" => "背景图像",
        "Imagem importada. Clique em dois pontos de medida conhecida para calibrar; arraste para posicionar." => {
            "图像已导入。点击已知距离的两个点进行校准；拖动以放置。"
        }
        "Imagem…" => "图像…",
        "Imagens" => "图像",
        "Importar imagem de fundo" => "导入背景图像",
        "Importar modelo 3D…" => "导入 3D 模型…",
        "Importar…" => "导入…",
        "Informações" => "信息",
        "Início" => "起点",
        "Início (x, y)" => "起点 (x, y)",
        "Itálico" => "斜体",
        "Lado direito" => "右侧",
        "Lado esquerdo" => "左侧",
        "Largura" => "宽度",
        "Legenda de símbolos (elétrica e hidráulica)" => "符号图例（电气和给排水）",
        "Licença" => "许可证",
        "Linhas (tubulação / eletroduto)" => "线条（管道 / 线管）",
        "Link" => "链接",
        "MCP desligado" => "MCP 已关闭",
        "Manter proporções" => "保持比例",
        "Marca" => "品牌",
        "Assistente IA" => "AI 助手",
        "O 3D New Era AI é grátis e aberto. O assistente com créditos é o que paga o desenvolvimento: cada pedido ajuda o projeto a seguir." => {
            "3D New Era AI 免费且开源。使用积分的助手是开发经费的来源：每一次请求都在帮助项目继续前进。"
        }
        "Me paga um café" => "请我喝杯咖啡",
        "Medida" => "测量",
        "Minha biblioteca" => "我的模型库",
        "Modelo" => "型号",
        "Modelo da biblioteca posicionado. Arraste para o lugar." => {
            "已放置模型库中的模型。拖动到合适位置。"
        }
        "Modelo importado. Ajuste medidas com Enter ou pelas alças." => {
            "模型已导入。可按 Enter 或拖动手柄调整尺寸。"
        }
        "Modelos 3D" => "3D 模型",
        "Modificar andar" => "修改楼层",
        "Modificar cota" => "修改标注",
        "Modificar cômodo" => "修改房间",
        "Modificar linha" => "修改线条",
        "Modificar parede" => "修改墙",
        "Modificar texto" => "修改文字",
        "Modificar · Excluir · Cancelar" => "修改 · 删除 · 取消",
        "Modificar…" => "修改…",
        "Mostrar bússola" => "显示指南针",
        "Move a seleção 1 cm (10 cm)" => "将所选对象移动 1 cm（10 cm）",
        "Mover vista" => "平移视图",
        "Máxima" => "最佳",
        "Móveis" => "家具",
        "Móveis na planta" => "平面图中的家具",
        "Nada encontrado." => "未找到任何内容。",
        "Negrito" => "粗体",
        "Nenhum espaço fechado por paredes aqui" => "此处没有被墙围合的空间",
        "Nenhum ponto" => "无点位",
        "Nenhum ponto de vista salvo" => "没有保存的视点",
        "Nome" => "名称",
        "Nome do projeto" => "项目名称",
        "Norte" => "北",
        "Nova versão da planta" => "新的平面图版本",
        "Nova versão em branco" => "新建空白版本",
        "Novo" => "新建",
        "Novo (Ctrl+N)" => "新建（Ctrl+N）",
        "Níveis na mesma elevação funcionam como layouts alternativos" => {
            "标高相同的楼层可作为备选布局"
        }
        "O andar e tudo o que está nele serão removidos (dá para desfazer)." => {
            "该楼层及其上的所有内容将被删除（可撤销）。"
        }
        "O projeto tem alterações que ainda não foram salvas." => "项目有尚未保存的更改。",
        "OBJ + MTL…" => "OBJ + MTL…",
        "OK" => "确定",
        "Opacidade" => "不透明度",
        "Ordem (mesma elevação)" => "顺序（相同标高）",
        "PDF (A3, ajustado à folha)…" => "PDF（A3，适应页面）…",
        "PDF 1:100…" => "PDF 1:100…",
        "PDF 1:50…" => "PDF 1:50…",
        "PNG…" => "PNG…",
        "Paredes" => "墙",
        "pelo eixo" => "按轴线",
        "por fora" => "总长",
        "A face de cada parede virada para este cômodo" => "每面墙朝向这个房间的一面",
        "Inteiras" => "完整",
        "Recortadas" => "剖切",
        "Baixas" => "降低",
        "Todas as paredes em pé" => "所有墙保持完整",
        "As paredes da frente descem para mostrar os cômodos" => "前方的墙降低以显示房间",
        "Todas as paredes descem" => "所有墙都降低",
        "Personalizada" => "自定义",
        "Peça" => "瓷砖",
        "Pintura" => "涂料",
        "Piso" => "地面",
        "Planta" => "平面图",
        "Pontilhado" => "点线",
        "Posição (x, y)" => "位置 (x, y)",
        "Potência da luz" => "灯光功率",
        "Preço" => "价格",
        "Problemas" => "问题",
        "Profundidade" => "深度",
        "Projeto em edição: novos símbolos e linhas vão para ele" => {
            "正在编辑的项目：新符号和线条将加入其中"
        }
        "Projetos (3D New Era AI, Sweet Home 3D)" => "项目（3D New Era AI、Sweet Home 3D）",
        "Pé-direito" => "层高",
        "Qualidade" => "质量",
        "Quantitativos" => "工程量",
        "Rascunho" => "草稿",
        "Recentes" => "最近",
        "Recortar" => "剪切",
        "Refazer" => "重做",
        "Refazer (Ctrl+Shift+Z)" => "重做 (Ctrl+Shift+Z)",
        "Referências dos cômodos" => "房间参照",
        "Remover imagem" => "移除图片",
        "Renderizar" => "渲染",
        "Renomear" => "重命名",
        "Rotação" => "旋转",
        "SVG em escala real…" => "按实际比例导出 SVG…",
        "Sair" => "退出",
        "Salvar" => "保存",
        "Salvar (Ctrl+S)" => "保存 (Ctrl+S)",
        "Salvar PNG…" => "保存 PNG…",
        "Salvar alterações?" => "保存更改？",
        "Salvar como…" => "另存为…",
        "Salvar ponto de vista" => "保存视点",
        "Scroll · botão do meio · F" => "滚轮 · 中键 · F",
        "Selecionar" => "选择",
        "Selecionar tudo" => "全选",
        "Selecionar · Mover vista · Paredes · Cômodos · Cotas · Texto" => {
            "选择 · 平移视图 · 墙 · 房间 · 尺寸标注 · 文字"
        }
        "Sem acabamento" => "无饰面",
        "Sem nome" => "未命名",
        "Sem seta" => "无箭头",
        "Seta aberta" => "空心箭头",
        "Seta cheia" => "实心箭头",
        "Setas (+Shift)" => "方向键 (+Shift)",
        "Shift (segurado)" => "Shift（按住）",
        "Sweet Home 3D" => "Sweet Home 3D",
        "Símbolos arquitetônicos" => "建筑符号",
        "Tamanho" => "尺寸",
        "Teto" => "天花板",
        "Texto" => "文字",
        "Tipo" => "类型",
        "Tracejado" => "虚线",
        "Traço" => "划线",
        "Traço e dois pontos" => "双点划线",
        "Traço e ponto" => "点划线",
        "Térreo" => "首层",
        "Unidade" => "单位",
        "Unir paredes selecionadas" => "连接所选墙体",
        "Usa o ponto de vista atual da vista 3D (aérea ou visitante)." => {
            "使用 3D 视图的当前视点（鸟瞰或漫游）。"
        }
        "Ver" => "视图",
        "Versão" => "版本",
        "Visitante" => "漫游",
        "Visitante — arraste: olhar · W/A/S/D ou setas: andar · Scroll: avançar · Esc: visão aérea" => {
            "漫游 — 拖动：环顾 · W/A/S/D 或方向键：行走 · 滚轮：前进 · Esc：鸟瞰视图"
        }
        "Vista de cima de todos" => "全部使用俯视图",
        "Visualização 3D requer o backend wgpu." => "3D 视图需要 wgpu 后端。",
        "Visão aérea" => "鸟瞰视图",
        "Frente" => "前",
        "Trás" => "后",
        "Topo" => "顶",
        "Visível" => "可见",
        "Visível no 3D" => "在 3D 中可见",
        "Zoom · mover vista · enquadrar" => "缩放 · 平移视图 · 适配视图",
        "glTF binário (.glb)…" => "二进制 glTF (.glb)…",
        "peças" => "个部件",
        "Área" => "面积",
        "Área na planta" => "平面图上的面积",
        "Ângulo" => "角度",
        "Cotas" => "尺寸标注",
        "Textos" => "文字",
        "Linhas" => "线条",
        "paredes" => "面墙",
        "cômodos" => "个房间",
        "móveis" => "件家具",
        "grupo de" => "一组",
        "Sala de estar" => "客厅",
        "Sala de jantar" => "餐厅",
        "Cozinha" => "厨房",
        "Quarto" => "卧室",
        "Banheiro" => "卫生间",
        "Lavanderia" => "洗衣房",
        "Escritório" => "办公室",
        "Portas e janelas" => "门窗",
        "Estrutura" => "结构",
        "Decoração" => "装饰",
        "Área externa" => "户外",
        "atual" => "当前",
        "Importado de {} — salve como projeto para manter tudo num arquivo" => {
            "已从 {} 导入 — 另存为项目，即可将所有内容保存在一个文件中"
        }
        "Aberto: {}" => "已打开：{}",
        " · {} aviso(s)" => " · {} 条警告",
        "⚠ Não foi possível abrir {}: {}" => "⚠ 无法打开 {}：{}",
        "Pontos de vista ({})" => "视点（{}）",
        "Ponto de vista {}" => "视点 {}",
        "Salvo em {}" => "已保存到 {}",
        "⚠ Não foi possível salvar: {}" => "⚠ 无法保存：{}",
        "Modelo 3D exportado para {}" => "3D 模型已导出到 {}",
        "⚠ Falha ao exportar: {}" => "⚠ 导出失败：{}",
        "Planta exportada para {}" => "平面图已导出到 {}",
        "⚠ Imagem inválida: {}" => "⚠ 图片无效：{}",
        "Modificar {} paredes" => "修改 {} 面墙",
        "Modificar {}" => "修改{}",
        "{} peças" => "{} 件",
        "Os pontos marcados estão a {} na escala atual." => "所标记的两点在当前比例下相距 {}。",
        "Fechar “{}”?" => "关闭“{}”？",
        "Excluir “{}”?" => "删除“{}”？",
        "Renderizando… {} s" => "正在渲染… {} 秒",
        "Pronta em {} s" => "已完成，用时 {} 秒",
        "Foto salva em {}" => "照片已保存到 {}",
        "Mostrar {}" => "显示{}",
        "Tema" => "主题",
        "Do sistema" => "跟随系统",
        "Noite" => "夜间",
        "Dia" => "日间",
        "luz" => "灯光",
        "Arraste ou dois dedos: girar · Shift: mover · Pinça ou scroll: zoom · F: enquadrar" => {
            "拖动或双指：环绕 · Shift：平移 · 捏合或滚轮：缩放 · F：适配视图"
        }
        "Aparência" => "外观",
        "Sofá 3 lugares" => "三人沙发",
        "Sofá 2 lugares" => "双人沙发",
        "Sofá em L (chaise)" => "L 形沙发（贵妃位）",
        "Poltrona" => "单人扶手椅",
        "Poltrona Win" => "Win 扶手椅",
        "Cadeira Ares" => "Ares 椅",
        "Mesa de centro" => "茶几",
        "Mesa lateral" => "边几",
        "Rack de TV" => "电视柜",
        "Televisão 55\"" => "55 英寸电视",
        "Estante" => "置物架",
        "Tapete" => "地毯",
        "Radiador de painel 60×10×50" => "板式散热器 60×10×50",
        "Radiador de painel 100×10×50" => "板式散热器 100×10×50",
        "Radiador de painel 120×10×50" => "板式散热器 120×10×50",
        "Convector elétrico 100×10×45" => "电对流取暖器 100×10×45",
        "Luminária de piso" => "落地灯",
        "Abajur de mesa" => "台灯",
        "Spot embutido LED 7 W" => "LED 嵌入式射灯 7 W",
        "Pendente" => "吊灯",
        "Painel LED 60×60 36 W" => "LED 面板灯 60×60 36 W",
        "Fita LED (perfil)" => "LED 灯带（铝型材）",
        "Mesa de jantar 4 lugares" => "四人餐桌",
        "Mesa de jantar 6 lugares" => "六人餐桌",
        "Mesa com 4 cadeiras" => "餐桌配 4 把椅子",
        "Mesa com 6 cadeiras" => "餐桌配 6 把椅子",
        "Mesa redonda" => "圆桌",
        "Cadeira" => "椅子",
        "Aparador" => "餐边柜",
        "Geladeira" => "冰箱",
        "Fogão 4 bocas" => "四眼灶",
        "Bancada com pia" => "带水槽台面",
        "Armário de cozinha (baixo)" => "橱柜地柜",
        "Armário aéreo" => "吊柜",
        "Coifa" => "抽油烟机",
        "Lava-louças" => "洗碗机",
        "Micro-ondas" => "微波炉",
        "Cooktop 4 bocas (embutir)" => "四眼嵌入式灶台",
        "Cuba de inox (embutir)" => "不锈钢水槽（嵌入式）",
        "Forno de embutir" => "嵌入式烤箱",
        "Ilha de cozinha" => "厨房岛台",
        "Banqueta alta" => "吧台凳",
        "Cama de casal" => "双人床",
        "Cama queen" => "大号双人床（Queen）",
        "Cama king" => "特大号双人床（King）",
        "Cama de solteiro" => "单人床",
        "Criado-mudo" => "床头柜",
        "Guarda-roupa" => "衣柜",
        "Cômoda" => "五斗柜",
        "Berço" => "婴儿床",
        "Vaso sanitário" => "马桶",
        "Gabinete com lavatório" => "浴室柜（带洗手盆）",
        "Box de chuveiro" => "淋浴底盘",
        "Box de vidro" => "玻璃淋浴隔断",
        "Banheira" => "浴缸",
        "Máquina de lavar" => "洗衣机",
        "Secadora" => "干衣机",
        "Tanque" => "洗衣池",
        "Escrivaninha" => "书桌",
        "Cadeira de escritório" => "办公椅",
        "Porta" => "门",
        "Porta dupla" => "双开门",
        "Porta de correr" => "推拉门",
        "Portão de garagem" => "车库门",
        "Vão livre" => "门洞",
        "Janela" => "窗",
        "Janela basculante" => "上悬窗",
        "Porta-janela" => "落地门窗",
        "Escada reta" => "直跑楼梯",
        "Pilar" => "方柱",
        "Coluna redonda" => "圆柱",
        "Sapata" => "基础",
        "Viga / caibro" => "梁 / 椽",
        "Painel" => "面板",
        "Telha ondulada" => "波纹瓦",
        "Gradil de ferro (guarda-corpo de barras verticais)" => "铁艺栏杆（竖向栏杆护栏）",
        "Guarda-corpo de vidro laminado com corrimão metálico" => "夹层玻璃护栏（带金属扶手）",
        "Fechamento de vidro da sacada (envidraçamento retrátil)" => "阳台玻璃封闭（可收折）",
        "Caixa" => "箱体",
        "Planta em vaso" => "盆栽",
        "Floreira" => "花槽",
        "Muro / cerca" => "围墙 / 栅栏",
        "Piscina" => "泳池",
        "Piscina oval" => "椭圆泳池",
        "Espreguiçadeira" => "躺椅",
        "Churrasqueira" => "烧烤炉",
        "Banco" => "长凳",
        "Árvore" => "树",
        "Carro" => "汽车",
        "Tomada baixa (30 cm)" => "低位插座（30 cm）",
        "Tomada média (1,10 m)" => "中位插座（1.10 m）",
        "Tomada alta (2,20 m)" => "高位插座（2.20 m）",
        "Interruptor simples" => "单联开关",
        "Interruptor duplo" => "双联开关",
        "Interruptor paralelo (three-way)" => "双控开关（three-way）",
        "Ponto de luz no teto" => "吸顶灯位",
        "Arandela (ponto de luz na parede)" => "壁灯（墙面灯位）",
        "Quadro de distribuição" => "配电箱",
        "Ponto de ar-condicionado" => "空调点位",
        "Ponto para chuveiro elétrico" => "电热水器点位",
        "Tomada de dados / TV" => "网络 / 电视插座",
        "Ponto de rede RJ45 (Cat 6)" => "RJ45 网络点位（六类）",
        "Ponto de TV (coaxial)" => "电视点位（同轴）",
        "Ponto de Wi-Fi no teto (access point)" => "吸顶 Wi-Fi 点位（AP）",
        "Quadro de telecomunicações (rack / DG)" => "弱电箱（机柜 / 总配线架）",
        "Campainha" => "门铃",
        "Torre de tomadas retrátil de embutir (furo 60 mm, 3 tomadas, plugue)" => {
            "嵌入式升降插座塔（开孔 60 mm，3 个插座，插头供电）"
        }
        "Torre de tomadas automática com indução (furo 85 mm, ligada à instalação)" => {
            "自动升降插座塔，带无线充电（开孔 85 mm，接入线路）"
        }
        "Torre de 4 tomadas + USB e indução (furo 100 mm)" => {
            "4 位插座塔 + USB 和无线充电（开孔 100 mm）"
        }
        "Caixa de tomadas de mesa (4 tomadas, RJ45, USB, HDMI; recorte 120×335 mm)" => {
            "桌面插座盒（4 个插座、RJ45、USB、HDMI；开孔 120×335 mm）"
        }
        "Tomada de embutir em móvel (furo 35 mm)" => "家具嵌入式插座（开孔 35 mm）",
        "Relé de automação (atrás do interruptor ou da luminária)" => {
            "智能继电器（装在开关或灯具后面）"
        }
        "Interruptor inteligente" => "智能开关",
        "Dimmer" => "调光器",
        "Sensor de presença de teto" => "吸顶人体感应器",
        "Fechadura eletrônica" => "电子锁",
        "Ponto de água fria" => "冷水点位",
        "Ponto de água quente" => "热水点位",
        "Ponto de esgoto" => "排水点位",
        "Caixa sifonada 150×150×50 (ralo)" => "存水弯地漏盒 150×150×50（地漏）",
        "Caixa sifonada 100×150×50 (ralo)" => "存水弯地漏盒 100×150×50（地漏）",
        "Caixa sifonada 150×185×75 (ralo)" => "存水弯地漏盒 150×185×75（地漏）",
        "Ralo sifonado 100 mm (fecho hídrico curto)" => "存水弯地漏 100 mm（浅水封）",
        "Ralo seco 100 mm" => "干式地漏 100 mm",
        "Ralo linear 70 cm (sem sifão)" => "线性地漏 70 cm（无存水弯）",
        "Ralo linear sifonado 70 cm" => "存水弯线性地漏 70 cm",
        "Ralo de águas pluviais (varanda descoberta, terraço)" => "雨水地漏（露天阳台、露台）",
        "Registro" => "截止阀",
        "Caixa de gordura" => "隔油池",
        "Grelha de ventilação permanente (gás)" => "常开通风格栅（燃气）",
        "Tubo de ventilação" => "通气管",
        "Caixa de inspeção" => "检查井",
        "Hidrômetro" => "水表",
        "Ponto de gás" => "燃气点位",
        "Drywall 73 mm" => "轻钢龙骨隔墙 73 mm",
        "Drywall 95 mm" => "轻钢龙骨隔墙 95 mm",
        "Drywall 115 mm" => "轻钢龙骨隔墙 115 mm",
        "Drywall 120 mm chapa dupla" => "轻钢龙骨隔墙 120 mm（双层板）",
        "Tijolo cerâmico 9 cm" => "黏土砖 9 cm",
        "Tijolo cerâmico 14 cm" => "黏土砖 14 cm",
        "Tijolo cerâmico 19 cm" => "黏土砖 19 cm",
        "Bloco de concreto 14 cm" => "混凝土砌块 14 cm",
        "Bloco de concreto 19 cm" => "混凝土砌块 19 cm",
        "Parede de concreto 10 cm" => "混凝土墙 10 cm",
        "Concreto armado 15 cm" => "钢筋混凝土 15 cm",
        "Steel frame 14 cm" => "轻钢结构 14 cm",
        "Wood frame 10 cm" => "木结构 10 cm",
        "Divisória de vidro" => "玻璃隔断",
        "Montante 48 mm + 1 chapa de 12,5 mm em cada face" => "48 mm 龙骨 + 每面一层 12.5 mm 板",
        "Montante 70 mm + 1 chapa de 12,5 mm em cada face" => "70 mm 龙骨 + 每面一层 12.5 mm 板",
        "Montante 90 mm + 1 chapa de 12,5 mm em cada face" => "90 mm 龙骨 + 每面一层 12.5 mm 板",
        "Montante 70 mm + 2 chapas de 12,5 mm em cada face (acústica)" => {
            "70 mm 龙骨 + 每面两层 12.5 mm 板（隔音）"
        }
        "Bloco de 9 cm + reboco de 2,5 cm em cada face" => "9 cm 砌块 + 每面 2.5 cm 抹灰",
        "Bloco de 14 cm + reboco de 2,5 cm em cada face" => "14 cm 砌块 + 每面 2.5 cm 抹灰",
        "Bloco de 19 cm + reboco de 2,5 cm em cada face" => "19 cm 砌块 + 每面 2.5 cm 抹灰",
        "Bloco estrutural de 14 cm + revestimento de 1,5 cm em cada face" => {
            "14 cm 承重砌块 + 每面 1.5 cm 饰面"
        }
        "Bloco estrutural de 19 cm + revestimento de 1,5 cm em cada face" => {
            "19 cm 承重砌块 + 每面 1.5 cm 饰面"
        }
        "Concreto moldado in loco, sistema parede de concreto" => "现浇混凝土，混凝土墙体系",
        "Parede estrutural de concreto armado" => "钢筋混凝土承重墙",
        "Perfil 90 mm + OSB e placa cimentícia/gesso" => "90 mm 型钢 + OSB 板和水泥板/石膏板",
        "Estrutura de madeira com fechamento em chapas" => "木框架结构，板材封面",
        "Vidro temperado de 10 mm" => "10 mm 钢化玻璃",
        "Madeira (réguas)" => "木地板（条板）",
        "Taco espinha de peixe" => "人字拼木地板",
        "Porcelanato / cerâmica" => "瓷砖 / 陶瓷砖",
        "Azulejo metrô" => "地铁砖",
        "Tijolo aparente" => "清水砖",
        "Pedra" => "石材",
        "Cimento queimado" => "水泥自流平",
        "Mármore" => "大理石",
        "Carpete" => "地毯",
        "Grama" => "草地",
        "Água (piscina)" => "水（泳池）",
        "Deck de madeira" => "木平台",
        "Projeto recuperado desta sessão." => "已恢复本次会话中的项目。",
        "No terminal:" => "在终端中：",
        "Os instaladores já registram sozinhos se o Claude Code estiver instalado." => {
            "如果已安装 Claude Code，安装程序会自动完成注册。"
        }
        "Configurações → Desenvolvedor → Editar configuração" => "设置 → 开发者 → 编辑配置",
        "Precisa do Node.js instalado para a ponte mcp-remote. Reinicie o Claude Desktop." => {
            "mcp-remote 桥接需要安装 Node.js。请重启 Claude Desktop。"
        }
        "Os instaladores já registram sozinhos se o Codex estiver instalado." => {
            "如果已安装 Codex，安装程序会自动完成注册。"
        }
        "Depois abra o Gemini CLI e peça o projeto." => "然后打开 Gemini CLI，让它打开你的项目。",
        "Use no modo agente do Copilot." => "在 Copilot 的代理模式中使用。",
        "Arquivo ~/.cursor/mcp.json" => "文件 ~/.cursor/mcp.json",
        "Reinicie o Cursor depois de salvar." => "保存后重启 Cursor。",
        "Outro app" => "其他应用",
        "Nas configurações de MCP do app (Cline, Roo Code, Cherry Studio, LM Studio…)" => {
            "在应用的 MCP 设置中（Cline、Roo Code、Cherry Studio、LM Studio…）"
        }
        "O que importa é o app falar MCP: o modelo pode ser qualquer um." => {
            "关键在于应用支持 MCP：模型可以任选。"
        }
        "agora" => "刚刚",
        "há {} s" => "{} 秒前",
        "há {} min" => "{} 分钟前",
        "há {} h" => "{} 小时前",
        "{} · {} chamadas" => "{} · {} 次调用",
        "MCP · esperando sua IA" => "MCP · 等待你的 AI 连接",
        "IA: só no aplicativo" => "AI：仅限应用内",
        "Conectar sua IA — clique para ver como" => "连接你的 AI — 点击查看方法",
        "IA" => "AI",
        "{} conectado · {}" => "{} 已连接 · {}",
        "Nenhuma IA conectada ainda" => "尚未连接任何 AI",
        "Conectar sua IA…" => "连接你的 AI…",
        "Copiar o endereço do MCP" => "复制 MCP 地址",
        "Endereço copiado" => "地址已复制",
        "Conectar sua IA" => "连接你的 AI",
        "O editor abre uma porta MCP: a sua IA desenha aqui dentro, em centímetros, e você vê acontecer." => {
            "编辑器会开放一个 MCP 端口：你的 AI 在这里以厘米为单位绘图，你可以实时看到。"
        }
        "Agora" => "当前",
        "Servidor MCP ligado" => "MCP 服务器已开启",
        "No navegador o editor roda sozinho: o MCP vive no aplicativo do computador." => {
            "在浏览器中编辑器独立运行：MCP 位于桌面应用中。"
        }
        "O servidor está desligado (--no-server): reabra o aplicativo sem essa opção." => {
            "服务器已关闭（--no-server）：请不带该选项重新打开应用。"
        }
        "Nenhuma IA conectada ainda — siga os três passos abaixo." => {
            "尚未连接任何 AI — 按以下三步操作即可。"
        }
        "1. Escolha o aplicativo de IA que você usa" => "1. 选择你使用的 AI 应用",
        "2. Cole isto onde ele pede" => "2. 将此内容粘贴到它要求的位置",
        "3. Peça alguma coisa" => "3. 向它提个要求",
        "Quantas paredes tem este projeto? Depois coloque uma janela de 120 cm na sala." => {
            "这个项目有几面墙？然后在客厅放一扇 120 cm 的窗。"
        }
        "Copiado" => "已复制",
        "Últimas chamadas" => "最近调用",
        "Nada ainda. Assim que sua IA usar uma ferramenta, ela aparece aqui." => {
            "暂无记录。你的 AI 一使用工具，就会显示在这里。"
        }
        "Baixar o aplicativo" => "下载应用",
        "{} conectado · {} chamadas · {}" => "{} 已连接 · {} 次调用 · {}",
        "{} conectou — sua IA já pode desenhar aqui" => {
            "{} 已连接 — 你的 AI 现在可以在这里绘图了"
        }
        "Registrar agora" => "立即注册",
        "Registrando…" => "正在注册…",
        "Roda esse mesmo comando aqui, sem abrir o terminal." => {
            "在这里运行同一命令，无需打开终端。"
        }
        "Registrado no {} — agora é só pedir" => "已在 {} 中注册 — 现在直接提要求即可",
        "Não deu para registrar: {}" => "无法注册：{}",
        "Ligue e esta aba ganha um endereço que a sua IA alcança. O projeto não sai daqui: o servidor no meio só passa recados." => {
            "开启后，此标签页会获得一个你的 AI 可访问的地址。项目始终留在这里：中间的服务器只负责传递消息。"
        }
        "Ligar o MCP nesta aba" => "在此标签页开启 MCP",
        "Ligando…" => "正在开启…",
        "Esta aba está no ar para a sua IA" => "你的 AI 已可访问此标签页",
        "Quem tiver o endereço abaixo pode editar este projeto: trate como senha." => {
            "任何持有以下地址的人都能编辑此项目：请像密码一样妥善保管。"
        }
        "Não deu para ligar: {}" => "无法开启：{}",
        "Tentar de novo" => "重试",
        "{} só no aplicativo do computador: aqui ele renderiza na CPU e travaria a aba" => {
            "{} 仅限桌面应用：在这里会用 CPU 渲染，导致标签页卡死"
        }
        "MCP desligado · ligar" => "MCP 已关闭 · 开启",
        "Desligar" => "关闭",
        "o relay recusou esta aba — ligue de novo" => "中继拒绝了此标签页 — 请重新开启",
        "Conectado como {}" => "已登录为 {}",
        "Com este endereço, o Claude, o ChatGPT e outras IAs chegam nesta aba entrando com a sua conta." => {
            "通过此地址，Claude、ChatGPT 等 AI 用你的账号登录即可访问此标签页。"
        }
        "Entrar para usar no Claude e no ChatGPT" => "登录以在 Claude 和 ChatGPT 中使用",
        "Com uma conta, a sua IA chega nesta aba por um endereço fixo, sem colar nada." => {
            "有了账号，你的 AI 可通过一个固定地址访问此标签页，无需粘贴任何内容。"
        }
        "Fecha o endereço. A sua IA perde o acesso na hora; o projeto continua aqui." => {
            "关闭该地址。你的 AI 会立即失去访问权限；项目仍保留在这里。"
        }
        "Conectar sua IA (no navegador, liga e desliga)" => "连接你的 AI（在浏览器中开启和关闭）",
        "3D" => "3D",
        "Catálogo · Planta · 3D (telas estreitas)" => "目录 · 平面图 · 3D（窄屏）",
        "o servidor que leva a sua IA até esta aba não respondeu — no aplicativo do computador o MCP não precisa dele" => {
            "将你的 AI 连接到此标签页的服务器没有响应 — 在桌面应用中 MCP 不需要它"
        }
        "Disciplina, camadas e andares" => "专业、图层和楼层",
        "IA · esperando" => "AI · 等待中",
        "Conectar IA" => "连接 AI",
        "{} conectado · {} chamadas" => "{} 已连接 · {} 次调用",
        "Esperando a sua IA chegar" => "正在等待你的 AI 接入",
        "Ainda não dá para alcançar esta janela" => "目前还无法访问此窗口",
        "Escolha o aplicativo de IA que você usa" => "选择你使用的 AI 应用",
        "Cole isto onde ele pede" => "将此内容粘贴到它要求的位置",
        "Peça alguma coisa" => "向它提个要求",
        "o endereço guardado não vale mais — ligue de novo" => "保存的地址已失效 — 请重新开启",
        "No ar, esperando a sua IA" => "已上线，正在等待你的 AI",
        "Quem tiver esse endereço edita este projeto: trate como senha." => {
            "任何持有该地址的人都能编辑此项目：请像密码一样妥善保管。"
        }
        "cooktop" => "灶台",
        "Controle de câmera" => "相机控制",
        "Pavimento e altura do olho" => "楼层与视点高度",
        "Térreo único (0.00 m)" => "单层（0.00 m）",
        "Posição, elevação e lente" => "位置、高度与镜头",
        "Pontos de vista salvos" => "已保存的视点",
        "Altura do olho" => "视点高度",
        "Sentado" => "坐姿",
        "Alto" => "高",
        "Nivelar (0°)" => "水平（0°）",
        "Avançar" => "前进",
        "Recuar" => "后退",
        "Subir {} cm" => "上升 {} cm",
        "Descer {} cm" => "下降 {} cm",
        "Atualizar o ponto de vista com a câmera atual" => "用当前相机更新视点",
        "Excluir ponto de vista salvo" => "删除已保存的视点",
        "Atualizar {}" => "更新 {}",
        "Excluir {}" => "删除 {}",
        "Nome do ponto de vista…" => "视点名称…",
        "Passe para o modo visitante para salvar a câmera" => "切换到漫游模式以保存相机",
        "Direção ({})" => "朝向（{}）",
        "Alinhar à esquerda" => "左对齐",
        "Centralizar na horizontal" => "水平居中",
        "Alinhar à direita" => "右对齐",
        "Alinhar em cima" => "顶部对齐",
        "Centralizar na vertical" => "垂直居中",
        "Alinhar embaixo" => "底部对齐",
        "Agrupar" => "组合",
        "Desagrupar" => "取消组合",
        "Alinhar e distribuir" => "对齐与分布",
        "Distribuir na horizontal" => "水平分布",
        "Distribuir na vertical" => "垂直分布",
        "Desligado" => "关",
        "A placa de vídeo parou e o editor foi reaberto. O que não estava salvo foi guardado." => {
            "显卡停止响应，编辑器已重新打开。未保存的内容已保留。"
        }
        "⚠ A placa de vídeo ficou sem memória: parte da cena pode não aparecer." => {
            "⚠ 显卡内存不足：部分场景可能无法显示。"
        }
        "Não foi possível abrir o editor" => "无法打开编辑器",
        "O editor não conseguiu usar a placa de vídeo deste computador: {}" => {
            "编辑器无法使用这台电脑的显卡：{}"
        }
        "Atualize o driver de vídeo e abra de novo. Numa máquina virtual ou sem driver de vídeo, o editor no navegador funciona: {}" => {
            "请更新显卡驱动后重新打开。在虚拟机上或没有显卡驱动时，可以使用浏览器版编辑器：{}"
        }
        "Recuperar projeto" => "恢复项目",
        "O programa foi fechado sem salvar este projeto. Uma cópia automática ficou guardada." => {
            "程序关闭时未保存此项目。已保留一份自动副本。"
        }
        "Recuperar" => "恢复",
        "Salvamento automático" => "自动保存",
        "Guarda uma cópia do projeto com alterações não salvas; se o programa fechar sem salvar, ela é oferecida ao abrir de novo." => {
            "为有未保存更改的项目保留一份副本；如果程序未保存就关闭，下次启动时会提供恢复。"
        }
        "Pavimento" => "楼层",
        "Lista de móveis" => "家具清单",
        "Lista de móveis…" => "家具清单…",
        "Todos os pavimentos" => "所有楼层",
        "Exportar CSV…" => "导出 CSV…",
        "Nenhum móvel neste pavimento: arraste peças do catálogo para a planta." => {
            "此楼层没有家具：从目录中将物件拖到平面图上。"
        }
        "Ordenar por esta coluna" => "按此列排序",
        "Clique numa linha para selecionar a peça na planta; clique duas vezes para modificá-la." => {
            "单击某行可在平面图中选中该物件；双击可修改它。"
        }
        "Imprimir…" => "打印…",
        "Imprimir" => "打印",
        "Carta (Letter)" => "Letter（信纸）",
        "Ajustada à folha" => "适应页面",
        "Papel" => "纸张",
        "Orientação" => "方向",
        "Retrato" => "纵向",
        "Paisagem" => "横向",
        "Escala da planta" => "平面图比例",
        "Incluir" => "包含",
        "Planta do pavimento" => "楼层平面图",
        "O PDF abre numa aba nova; imprima de lá." => "PDF 会在新标签页中打开；请从那里打印。",
        "O PDF vai para a impressora padrão do sistema; sem ela, abre no visualizador de PDF." => {
            "PDF 将发送到系统默认打印机；如果没有，则在 PDF 查看器中打开。"
        }
        "Salvar PDF…" => "保存 PDF…",
        "Imprimindo" => "正在打印",
        "Enviado para a impressora." => "已发送到打印机。",
        "nenhuma impressora nem visualizador de PDF encontrados" => "未找到打印机或 PDF 查看器",
        "Quantas vezes a imagem se repete (2 desenha pela metade)" => {
            "图像重复的次数（2 表示以一半大小绘制）"
        }
        "Restaurar" => "重置",
        "Volta ao material do arquivo" => "恢复为文件自带的材质",
        "Teto inclinado" => "斜吊顶",
        "O teto acompanha o perfil das paredes (empenas, meia-água) em vez de ficar plano na altura do pavimento" => {
            "吊顶随墙体轮廓（山墙、单坡）变化，而不是在楼层高度保持水平"
        }
        "Cor da luz" => "灯光颜色",
        "Materiais do modelo" => "模型材质",
        "Lendo o modelo…" => "正在读取模型…",
        "O modelo não tem materiais com nome." => "该模型没有已命名的材质。",
        "A cada {} min" => "每 {} 分钟",
        "Salvo automaticamente há {} min." => "{} 分钟前已自动保存。",
        "Lista de móveis salva em {}" => "家具清单已保存到 {}",
        "Sem impressora pelo sistema: o PDF foi entregue ao visualizador de PDF; se ele não abrir, abra o arquivo {}" => {
            "没有系统打印机：PDF 已交给 PDF 查看器；如果未打开，请打开文件 {}"
        }
        "⚠ Falha ao imprimir: {}" => "⚠ 打印失败：{}",
        "Agrupar · Desagrupar" => "组合 · 取消组合",
        "O navegador não abriu a aba nova: o PDF foi baixado; imprima de lá." => {
            "浏览器未打开新标签页：PDF 已下载；请从那里打印。"
        }
        "⚠ Outra tarefa estava em andamento: o PDF não foi salvo. Tente de novo." => {
            "⚠ 另一项任务正在进行：PDF 未保存。请重试。"
        }
        "Escada" => "楼梯",
        "Forma" => "形状",
        "Em L" => "L 形",
        "Em U" => "U 形",
        "Caracol" => "螺旋",
        "Espelhos" => "踢面",
        "Automático" => "自动",
        "Piso do degrau" => "踏面",
        "Largura do lance" => "梯段宽度",
        "Degraus em leque" => "扇形踏步",
        "Patamar" => "平台",
        "Coluna" => "立柱",
        "Virar à esquerda" => "向左转",
        "Corrimão" => "扶手",
        "Espelho {} · piso {} · 2E+P {}" => "踢面 {} · 踏面 {} · 2R+G {}",
        "Fora da faixa confortável: espelho até 18 cm, piso de 25 cm ou mais, 2E+P de 60 a 66 cm." => {
            "超出舒适范围：踢面不超过 18 cm，踏面不小于 25 cm，2R+G 在 60 至 66 cm 之间。"
        }
        "Escada em L" => "L 形楼梯",
        "Escada em U" => "U 形楼梯",
        "Escada caracol" => "螺旋楼梯",
        "Gerar telhado" => "生成屋顶",
        "Gerar telhado…" => "生成屋顶…",
        "Sobre" => "覆盖范围",
        "As paredes do pavimento" => "本楼层的墙",
        "Os cômodos selecionados" => "选中的房间",
        "Quatro águas" => "四坡顶",
        "Duas águas" => "双坡顶",
        "Uma água" => "单坡顶",
        "Beiral" => "挑檐",
        "Altura do beiral" => "檐口高度",
        "As paredes passam a seguir o telhado. Contornos com ângulos retos ou convexos." => {
            "墙体随后会贴合屋顶。轮廓需为直角或凸多边形。"
        }
        "Não há paredes nem cômodos para cobrir com um telhado." => "没有可加盖屋顶的墙或房间。",
        "O contorno precisa de pelo menos 3 cantos em volta de uma área." => {
            "轮廓至少需要围绕一个区域的 3 个角点。"
        }
        "Um telhado de duas águas precisa de um contorno com ângulos retos; use quatro águas ou uma água." => {
            "双坡顶需要直角轮廓；请使用四坡顶或单坡顶。"
        }
        "Este contorno não tem ângulos retos nem é convexo; use uma água, ou vários telhados." => {
            "此轮廓既没有直角也不是凸多边形；请使用单坡顶，或多个屋顶。"
        }
        "O contorno não deixou nenhuma água de telhado." => "该轮廓无法生成任何屋面。",
        "Não foi possível gerar o telhado: {}" => "无法生成屋顶：{}",
        "O contorno se cruza; desenhe-o sem lados que se cruzem." => {
            "轮廓自相交；请绘制成任意两条边都不相交。"
        }
        "O beiral fecha um recorte do contorno (os beirais se cruzariam); use um beiral menor." => {
            "挑檐封住了轮廓的凹口（檐口会相交）；请减小挑檐。"
        }
        "DXF para CAD (camadas, cm)…" => "DXF 用于 CAD（图层，cm）…",
        "Assistente de IA: peça em texto e ele desenha" => "AI 助手：用文字描述，它来绘制",
        "Parado. O que já foi feito volta com um Ctrl+Z." => {
            "已停止。已完成的操作按一次 Ctrl+Z 即可撤销。"
        }
        "Parei no limite de passos deste pedido." => "已达到此请求的步数上限，已停止。",
        "A resposta passou do tamanho máximo." => "回复超过了最大长度。",
        "O provedor recusou o pedido." => "提供商拒绝了该请求。",
        "Parei antes de passar do teto de gasto deste pedido." => {
            "为避免超出此请求的费用上限，已停止。"
        }
        "Assistente" => "助手",
        "Trocar provedor ou modelo" => "更换提供商或模型",
        "Peça o que quiser no projeto aberto, como um quarto de 4 × 5 m mobiliado ou uma sala mais iluminada. Cada pedido se desfaz com um Ctrl+Z." => {
            "在当前项目中提出任何要求，比如一间 4 × 5 m 的带家具卧室，或更明亮的客厅。每个请求都可以按一次 Ctrl+Z 撤销。"
        }
        "Custo: o que o seu provedor cobrar (modelo sem preço na tabela)." => {
            "费用：以你的提供商收费为准（该模型不在价格表中）。"
        }
        "O que fazer no projeto?" => "要在项目中做什么？",
        "Parar" => "停止",
        "Enviar" => "发送",
        "Nova conversa" => "新对话",
        "Quem responde?" => "由谁回答？",
        "modelo local, experimental" => "本地模型，实验性",
        "sua chave" => "你的密钥",
        "Pensar mais (modelo maior, custa cerca de 8 vezes mais)" => {
            "深度思考（更大的模型，费用约为 8 倍）"
        }
        "Endereço do Ollama" => "Ollama 地址",
        "Chave guardada. Cole outra para trocar." => "密钥已保存。粘贴新的密钥即可替换。",
        "Sua chave de API" => "你的 API 密钥",
        "A chave fica guardada neste navegador e qualquer script desta página consegue lê-la. Use uma chave com limite de gasto no provedor." => {
            "密钥保存在此浏览器中，此页面上的任何脚本都能读取它。请使用在提供商处设置了消费上限的密钥。"
        }
        "A chave fica no chaveiro do sistema e vai direto ao provedor: o 3D New Era nunca a vê." => {
            "密钥保存在系统钥匙串中并直接发送给提供商：3D New Era 永远看不到它。"
        }
        "Esquecer a chave" => "删除密钥",
        "Pronto" => "完成",
        "Usar créditos do 3D New Era" => "使用 3D New Era 积分",
        "Em breve: o assistente sem conta em provedor, pagando antes só o que for usar. Nada é vendido ainda." => {
            "即将推出：无需提供商账号即可使用助手，只需预付实际用量。目前尚未开售。"
        }
        "Anotado. Avisamos quando existir." => "已记录。推出时我们会通知你。",
        "Me avise" => "通知我",
        "Assistente de IA" => "AI 助手",
        "Créditos concedidos" => "赠送积分",
        "Compra de créditos" => "购买积分",
        "Créditos vencidos" => "过期积分",
        "Foto renderizada" => "渲染照片",
        "Vídeo renderizado" => "渲染视频",
        "Ajuste" => "调整",
        "Foto" => "照片",
        "Vídeo, por segundo" => "视频（按秒）",
        "rascunho" => "草稿",
        "boa" => "良好",
        "máxima" => "最高",
        "Não foi possível guardar a sessão: {}" => "无法保存会话：{}",
        "O tempo para entrar acabou. Tente de novo." => "登录超时。请重试。",
        "Não foi possível ler os créditos: {}" => "无法读取积分：{}",
        "A sessão terminou. Entre de novo com a sua conta." => "会话已结束。请重新登录你的账号。",
        "Esta página não consegue receber a entrada." => "此页面无法接收登录信息。",
        "Não foi possível entrar: {}" => "无法登录：{}",
        "A entrada foi recusada no navegador." => "浏览器中的登录被拒绝。",
        "Pronto. Pode fechar esta aba e voltar ao 3D New Era AI." => {
            "完成。你可以关闭此标签页并返回 3D New Era AI。"
        }
        "Não foi possível entrar. Volte ao 3D New Era AI e tente de novo." => {
            "无法登录。请返回 3D New Era AI 并重试。"
        }
        "Sem créditos para este pedido. Veja o saldo em Créditos, ou use a sua própria chave." => {
            "积分不足，无法完成此请求。请在“积分”中查看余额，或使用你自己的密钥。"
        }
        "O assistente hospedado está desligado agora. Use a sua própria chave enquanto isso." => {
            "托管助手目前已关闭。在此期间请使用你自己的密钥。"
        }
        "O assistente hospedado chegou ao limite de hoje. Tente amanhã, ou use a sua própria chave." => {
            "托管助手已达到今日上限。请明天再试，或使用你自己的密钥。"
        }
        "A sessão foi renovada no meio do pedido. Envie de novo para continuar." => {
            "请求过程中会话已续期。请重新发送以继续。"
        }
        "Saldo: {} créditos" => "余额：{} 积分",
        "Saldo: …" => "余额：…",
        "Créditos" => "积分",
        "Saldo, extrato e preços" => "余额、明细与价格",
        "créditos da sua conta" => "你账号中的积分",
        "Sair da conta" => "退出登录",
        "Esperando a entrada no navegador…" => "正在等待浏览器中完成登录…",
        "Abrir a página de entrada" => "打开登录页面",
        "O assistente sem conta em provedor: entre com a sua conta do 3D New Era e use os créditos dela. Durante o teste os créditos são concedidos; ainda não há compra." => {
            "无需提供商账号即可使用助手：登录你的 3D New Era 账号并使用其中的积分。测试期间积分为赠送，暂不支持购买。"
        }
        "Usar créditos do 3D New Era — entrar" => "使用 3D New Era 积分 — 登录",
        "{} créditos" => "{} 积分",
        "Do plano: {} · De pacotes: {}" => "套餐：{} · 积分包：{}",
        "Durante o teste os créditos são concedidos pelo 3D New Era; ainda não há compra." => {
            "测试期间积分由 3D New Era 赠送，暂不支持购买。"
        }
        "Extrato" => "明细",
        "Nada no extrato ainda." => "暂无明细。",
        "Preço de cada render" => "每次渲染的价格",
        "até {} MP" => "最高 {} MP",
        "Tabela de preços de {}" => "{} 价格表",
        "Atualizar" => "刷新",
        "Entre com a sua conta do 3D New Era para usar os créditos." => {
            "登录你的 3D New Era 账号以使用积分。"
        }
        "Não foi possível renovar a sessão: {}" => "无法续期会话：{}",
        "Escolha um modelo antes." => "请先选择一个模型。",
        "Falta a chave de API." => "缺少 API 密钥。",
        "o provedor não respondeu a esta página (rede, ou ele não aceita chamadas do navegador)" => {
            "提供商未响应此页面（网络问题，或其不接受来自浏览器的调用）"
        }
        "Erro do provedor: {}" => "提供商错误：{}",
        "Custo estimado desta conversa: US$ {}" => "本次对话预估费用：US$ {}",
        "Conferindo o layout" => "正在检查布局",
        "Procurando no catálogo" => "正在搜索目录",
        "Colocando móveis" => "正在摆放家具",
        "Escolhendo acabamentos" => "正在选择饰面",
        "Projetando a marcenaria" => "正在设计木作",
        "Verificando o projeto" => "正在检查项目",
        "Gerando imagem" => "正在生成图像",
        "Pensando…" => "思考中…",
        "Feito" => "完成",
        "{} passo|{} passos" => "{} 步",
        "Ver os passos" => "查看步骤",
        "Modelo local: {}" => "本地模型：{}",
        "Sua chave: {}" => "你的密钥：{}",
        "Entre e ganhe {} fotos grátis na nuvem" => "登录即可获得 {} 张免费云端照片",
        "O assistente funciona com créditos: assine o Pro ou compre um pacote quando precisar." => {
            "助手使用积分运行：订阅 Pro 或在需要时购买积分包。"
        }
        "Entrar" => "登录",
        "{} de {} fotos grátis" => "剩余 {} / {} 张免费照片",
        "Foto na nuvem, depois das grátis: {} créditos" => {
            "免费额度用完后，每张云端照片：{} 积分"
        }
        "Assinar Pro" => "订阅 Pro",
        "Comprar créditos" => "购买积分",
        "Seus créditos acabaram" => "你的积分已用完",
        "Assine o Pro ou compre um pacote para continuar. Os créditos entram assim que o pagamento é confirmado." => {
            "订阅 Pro 或购买积分包以继续。付款确认后积分会立即到账。"
        }
        "Pro · US$ {}/ano" => "Pro · US$ {}/年",
        "Pro · US$ {}/mês" => "Pro · US$ {}/月",
        "Pro · US$ {}" => "Pro · US$ {}",
        "{} créditos · US$ {}" => "{} 积分 · US$ {}",
        "Código da conta" => "账号代码",
        "Vai pagar com outro e-mail? Cole este código na nota do Buy Me a Coffee." => {
            "用其他邮箱付款？请将此代码粘贴到 Buy Me a Coffee 的留言中。"
        }
        "Mobiliar um quarto 4×5 m" => "为一间 4×5 m 的卧室配置家具",
        "Corrigir móveis virados para a parede" => "修正朝向墙壁的家具",
        "Gerar uma foto da sala" => "生成一张客厅照片",
        "Iluminar melhor a cozinha" => "让厨房更明亮",
        "O que vamos fazer no projeto?" => "要在项目中做什么？",
        "Peça em palavras: o assistente desenha, mobilia e gera imagens no projeto aberto. Cada pedido se desfaz com um Ctrl+Z." => {
            "用文字描述：助手会在当前项目中绘图、布置家具并生成图像。每个请求都可以按一次 Ctrl+Z 撤销。"
        }
        "Padrão · ~{} créditos" => "标准 · 约 {} 积分",
        "Pensar mais · ~{} créditos" => "深度思考 · 约 {} 积分",
        "Padrão · sua chave" => "标准 · 你的密钥",
        "Pensar mais · sua chave" => "深度思考 · 你的密钥",
        "Pensar mais usa um modelo maior: acerta mais e custa cerca de 8 vezes mais." => {
            "深度思考使用更大的模型：更准确，费用约为 8 倍。"
        }
        "Avançado: usar sua própria chave" => "高级：使用你自己的密钥",
        "O assistente usa os créditos do 3D New Era. Aqui ele passa a usar a sua própria chave de API, que vai direto ao provedor e é cobrada por ele, ou um modelo no seu computador, de graça." => {
            "助手默认使用 3D New Era 积分。在这里可以改用你自己的 API 密钥（直接发送给提供商并由其计费），或免费使用你电脑上的模型。"
        }
        "Sem créditos para este pedido." => "积分不足，无法完成此请求。",
        "Falta a chave de API. Cole-a em Preferências › Avançado." => {
            "缺少 API 密钥。请在 偏好设置 › 高级 中粘贴。"
        }
        "Relatar um problema" => "报告问题",
        "Conectar com um clique" => "一键连接",
        "Use a IA que você já tem, de graça: um clique e ela já pode desenhar aqui." => {
            "免费使用您已有的 AI：点一下，它就能在这里绘图。"
        }
        "encontrado neste computador" => "已在本机找到",
        "Ver como" => "查看步骤",
        "Conectar" => "连接",
        "Roda o comando de registro aqui, sem abrir o terminal." => {
            "在这里直接运行注册命令，无需打开终端。"
        }
        "Acrescenta o 3D New Era AI nas configurações do Claude Desktop, guardando uma cópia das antigas." => {
            "将 3D New Era AI 添加到 Claude Desktop 的设置中，并保留旧设置的副本。"
        }
        "Abre o app, que pergunta se pode instalar o servidor." => {
            "打开应用，应用会询问是否可以安装该服务器。"
        }
        "Pelo conector na nuvem, com os projetos na sua conta." => {
            "通过云端连接器，使用您账户中的项目。"
        }
        "Claude Desktop configurado: feche e abra o Claude Desktop para ele aparecer" => {
            "Claude Desktop 已配置：关闭并重新打开 Claude Desktop 即可看到"
        }
        "Não deu para configurar o Claude Desktop: {}" => "无法配置 Claude Desktop：{}",
        "Ou configure à mão" => "或手动配置",
        "Usar a IA que você já tem (Claude, ChatGPT, Codex…)" => {
            "使用您已有的 AI（Claude、ChatGPT、Codex…）"
        }
        "De graça, pelo MCP: a sua IA desenha neste projeto e você vê cada mudança." => {
            "免费，通过 MCP：您的 AI 在这个项目中绘图，每一处改动您都能看到。"
        }
        _ => return None,
    })
}
