//! Traducciones de la interfaz.
//!
//! El español es el idioma de origen del proyecto y no necesita tabla: se usa
//! el texto tal cual. Inglés, portugués y japonés se resuelven con `t(...)`;
//! cualquier cadena sin traducir cae de vuelta al español.

use std::sync::atomic::{AtomicU8, Ordering};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Lang {
    #[default]
    Es,
    En,
    Pt,
    Ja,
    Fi,
    Zh,
    De,
    Ko,
}

impl Lang {
    pub const ALL: [Self; 8] = [
        Self::Es,
        Self::En,
        Self::Pt,
        Self::Ja,
        Self::Fi,
        Self::Zh,
        Self::De,
        Self::Ko,
    ];

    pub fn code(self) -> &'static str {
        match self {
            Self::Es => "ES",
            Self::En => "EN",
            Self::Pt => "PT",
            Self::Ja => "JA",
            Self::Fi => "FI",
            Self::Zh => "ZH",
            Self::De => "DE",
            Self::Ko => "KO",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Es => "Español",
            Self::En => "English",
            Self::Pt => "Português",
            Self::Ja => "日本語",
            Self::Fi => "Suomi",
            Self::Zh => "中文",
            Self::De => "Deutsch",
            Self::Ko => "한국어",
        }
    }

    fn index(self) -> u8 {
        match self {
            Self::Es => 0,
            Self::En => 1,
            Self::Pt => 2,
            Self::Ja => 3,
            Self::Fi => 4,
            Self::Zh => 5,
            Self::De => 6,
            Self::Ko => 7,
        }
    }

    fn from_index(value: u8) -> Self {
        match value {
            1 => Self::En,
            2 => Self::Pt,
            3 => Self::Ja,
            4 => Self::Fi,
            5 => Self::Zh,
            6 => Self::De,
            7 => Self::Ko,
            _ => Self::Es,
        }
    }
}

static CURRENT: AtomicU8 = AtomicU8::new(0);

pub fn set_lang(lang: Lang) {
    CURRENT.store(lang.index(), Ordering::Relaxed);
}

pub fn lang() -> Lang {
    Lang::from_index(CURRENT.load(Ordering::Relaxed))
}

macro_rules! translations {
    ($($es:expr => [$en:expr, $pt:expr, $ja:expr]),* $(,)?) => {
        /// Traduce una cadena de la interfaz. Si no hay traducción se devuelve
        /// el texto original en español. Los idiomas añadidos después
        /// (finés, chino, alemán y coreano) consultan la tabla extendida y
        /// caen al inglés si falta la traducción.
        pub fn t(key: &str) -> &str {
            match lang() {
                Lang::Es => key,
                Lang::En => match key { $($es => $en,)* _ => key },
                Lang::Pt => match key { $($es => $pt,)* _ => key },
                Lang::Ja => match key { $($es => $ja,)* _ => key },
                other => ext_translate(other, key)
                    .unwrap_or_else(|| match key { $($es => $en,)* _ => key }),
            }
        }
    };
}

translations! {
    // Navegación y cabecera ------------------------------------------------
    "Sistemas dinámicos" => ["Dynamic systems", "Sistemas dinâmicos", "動的システム"],
    "Osciloscopio y control" => ["Scope & control", "Osciloscópio e controle", "オシロスコープと制御"],
    "Diagrama de bloques" => ["Block diagram", "Diagrama de blocos", "ブロック線図"],
    "VISTA" => ["VIEW", "VISTA", "ビュー"],
    "IDIOMA" => ["LANGUAGE", "IDIOMA", "言語"],
    "LABORATORIO" => ["LAB", "LABORATÓRIO", "ラボ"],
    "EN VIVO" => ["LIVE", "AO VIVO", "ライブ"],
    "EN PAUSA" => ["PAUSED", "EM PAUSA", "一時停止"],
    "PAUSA" => ["PAUSE", "PAUSA", "停止"],
    "VEL." => ["SPD", "VEL.", "速度"],
    "Sistema activo" => ["Active system", "Sistema ativo", "アクティブシステム"],
    "Sistema activo · espejo" => ["Active system · mirror", "Sistema ativo · espelho", "アクティブシステム · ミラー"],
    "● ESTABLE" => ["● STABLE", "● ESTÁVEL", "● 安定"],
    "● MARGINAL" => ["● MARGINAL", "● MARGINAL", "● 限界安定"],
    "● INESTABLE" => ["● UNSTABLE", "● INSTÁVEL", "● 不安定"],
    "Volver al menú de inicio (H)" => ["Back to start menu (H)", "Voltar ao menu inicial (H)", "スタートメニューに戻る (H)"],
    "LABORATORIO INTERACTIVO DE SISTEMAS DINÁMICOS" => [
        "INTERACTIVE DYNAMIC SYSTEMS LAB",
        "LABORATÓRIO INTERATIVO DE SISTEMAS DINÂMICOS",
        "動的システム インタラクティブ実験室"
    ],
    "LABORATORIO DE SISTEMAS DINÁMICOS" => [
        "DYNAMIC SYSTEMS LAB",
        "LABORATÓRIO DE SISTEMAS DINÂMICOS",
        "動的システム実験室"
    ],

    // Laboratorios ---------------------------------------------------------
    "Circuito RLC" => ["RLC circuit", "Circuito RLC", "RLC回路"],
    "Masa–resorte" => ["Mass–spring", "Massa–mola", "質量–ばね"],
    "Motor DC" => ["DC motor", "Motor DC", "DCモーター"],
    "Sistema neumático" => ["Pneumatic system", "Sistema pneumático", "空気圧システム"],
    "Sistema hidráulico" => ["Hydraulic system", "Sistema hidráulico", "油圧システム"],
    "M.A.S." => ["S.H.M.", "M.H.S.", "単振動"],
    "Neumático" => ["Pneumatic", "Pneumático", "空気圧"],
    "Hidráulico" => ["Hydraulic", "Hidráulico", "油圧"],
    "Red escalera R–L–C" => ["R–L–C ladder network", "Rede escada R–L–C", "R–L–C はしご回路"],
    "Cadena mecánica acoplada" => ["Coupled mechanical chain", "Cadeia mecânica acoplada", "連成機械系"],
    "Armadura + inercia" => ["Armature + inertia", "Armadura + inércia", "電機子 + 慣性"],
    "Aire comprimido · R–L–C" => ["Compressed air · R–L–C", "Ar comprimido · R–L–C", "圧縮空気 · R–L–C"],
    "Aceite a presión · R–L–C" => ["Pressurized oil · R–L–C", "Óleo pressurizado · R–L–C", "圧油 · R–L–C"],
    "Circuito pasivo RLC. Añade células L–C y observa cómo crece el orden de la función de transferencia." => [
        "Passive RLC circuit. Add L–C cells and watch the order of the transfer function grow.",
        "Circuito RLC passivo. Adicione células L–C e veja a ordem da função de transferência crescer.",
        "受動RLC回路。L–Cセルを追加して伝達関数の次数が増えるのを観察します。"
    ],
    "Masa oscilando frente a un muro. Cada masa acoplada incorpora dos estados y eleva el orden del modelo." => [
        "Mass oscillating against a wall. Each coupled mass adds two states and raises the model order.",
        "Massa oscilando diante de uma parede. Cada massa acoplada acrescenta dois estados e eleva a ordem do modelo.",
        "壁の前で振動する質量。質量を追加するごとに2状態が増え、モデルの次数が上がります。"
    ],
    "Motor de continua con dinámica eléctrica y mecánica. Acopla un volante flexible para excitar el eje." => [
        "DC motor with electrical and mechanical dynamics. Couple a flexible flywheel to excite the shaft.",
        "Motor de corrente contínua com dinâmica elétrica e mecânica. Acople um volante flexível para excitar o eixo.",
        "電気的・機械的動特性をもつ直流モーター。柔軟なフライホイールを結合して軸を加振します。"
    ],
    "Línea de aire comprimido con orificio, inercia del aire y acumulador. Un R–L–C fluido de segundo orden." => [
        "Compressed-air line with orifice, air inertia and accumulator. A second-order fluid R–L–C.",
        "Linha de ar comprimido com orifício, inércia do ar e acumulador. Um R–L–C fluido de segunda ordem.",
        "オリフィス、空気の慣性、アキュムレータをもつ圧縮空気ライン。2次の流体R–L–Cです。"
    ],
    "Circuito hidráulico con válvula, columna de aceite y acumulador. Un R–L–C fluido de segundo orden." => [
        "Hydraulic circuit with valve, oil column and accumulator. A second-order fluid R–L–C.",
        "Circuito hidráulico com válvula, coluna de óleo e acumulador. Um R–L–C fluido de segunda ordem.",
        "バルブ、油柱、アキュムレータをもつ油圧回路。2次の流体R–L–Cです。"
    ],
    "Péndulo" => ["Pendulum", "Pêndulo", "振り子"],
    "Simple e invertido · Taylor" => ["Simple and inverted · Taylor", "Simples e invertido · Taylor", "単振り子・倒立 · テイラー"],
    "Péndulo simple e invertido no lineales, linealizados con la serie de Taylor. Estabiliza el invertido y compara con la respuesta truncada." => [
        "Nonlinear simple and inverted pendulums, linearized with the Taylor series. Stabilize the inverted one and compare against the truncated response.",
        "Pêndulos simples e invertido não lineares, linearizados com a série de Taylor. Estabilize o invertido e compare com a resposta truncada.",
        "テイラー級数で線形化した非線形の単振り子と倒立振り子。倒立を安定化し、打ち切り応答と比較します。"
    ],
    "Péndulo simple" => ["Simple pendulum", "Pêndulo simples", "単振り子"],
    "Péndulo invertido" => ["Inverted pendulum", "Pêndulo invertido", "倒立振り子"],
    "Sin perturbación" => ["No disturbance", "Sem perturbação", "外乱なし"],
    "Impulso" => ["Impulse", "Impulso", "インパルス"],
    "Serie de Taylor" => ["Taylor series", "Série de Taylor", "テイラー級数"],
    "Perturbación" => ["Disturbance", "Perturbação", "外乱"],
    "Modo" => ["Mode", "Modo", "モード"],
    "Gravedad" => ["Gravity", "Gravidade", "重力"],
    "Longitud" => ["Length", "Comprimento", "長さ"],
    "Parámetros del péndulo" => ["Pendulum parameters", "Parâmetros do pêndulo", "振り子のパラメータ"],
    "Parámetros del carro–péndulo" => ["Cart–pole parameters", "Parâmetros do carro–pêndulo", "台車–振り子のパラメータ"],
    "Masa del carro" => ["Cart mass", "Massa do carro", "台車質量"],
    "Masa del péndulo" => ["Pendulum mass", "Massa do pêndulo", "振り子質量"],
    "Longitud del péndulo" => ["Pendulum length", "Comprimento do pêndulo", "振り子長さ"],
    "Fricción del carro" => ["Cart friction", "Atrito do carro", "台車摩擦"],
    "Fricción del pivote" => ["Pivot friction", "Atrito do pivô", "支点摩擦"],
    "Amplitud de la perturbación" => ["Disturbance amplitude", "Amplitude da perturbação", "外乱振幅"],
    "Frecuencia de la perturbación" => ["Disturbance frequency", "Frequência da perturbação", "外乱周波数"],
    "Perturbar" => ["Disturb", "Perturbar", "外乱を与える"],
    "Taylor" => ["Taylor", "Taylor", "テイラー"],

    // Excitación -----------------------------------------------------------
    "Escalón" => ["Step", "Degrau", "ステップ"],
    "Senoidal" => ["Sine", "Senoidal", "正弦波"],
    "Cuadrada" => ["Square", "Quadrada", "方形波"],
    "Triangular" => ["Triangle", "Triangular", "三角波"],

    // Control --------------------------------------------------------------
    "Lazo abierto" => ["Open loop", "Malha aberta", "開ループ"],
    "Adelanto/Atraso" => ["Lead/Lag", "Avanço/Atraso", "進み/遅れ"],
    "ABIERTO" => ["OPEN", "ABERTO", "開"],
    "Adelanto" => ["Lead", "Avanço", "進み"],
    "Atraso" => ["Lag", "Atraso", "遅れ"],

    // Análisis -------------------------------------------------------------
    "Análisis dinámico" => ["Dynamic analysis", "Análise dinâmica", "動的解析"],
    "Modelo" => ["Model", "Modelo", "モデル"],
    "Polos" => ["Poles", "Polos", "極"],
    "Estado" => ["State", "Estado", "状態"],
    "Discreto" => ["Discrete", "Discreto", "離散"],
    "Ensayo" => ["Test", "Ensaio", "試験"],
    "Control" => ["Control", "Controle", "制御"],

    // Secciones del panel izquierdo ---------------------------------------
    "Excitación" => ["Excitation", "Excitação", "励振"],
    "Regulación" => ["Regulation", "Regulação", "制御"],
    "Estructura" => ["Structure", "Estrutura", "構造"],
    "Parámetros eléctricos" => ["Electrical parameters", "Parâmetros elétricos", "電気パラメータ"],
    "Parámetros mecánicos" => ["Mechanical parameters", "Parâmetros mecânicos", "機械パラメータ"],
    "Parámetros del motor" => ["Motor parameters", "Parâmetros do motor", "モーターパラメータ"],
    "Parámetros del fluido" => ["Fluid parameters", "Parâmetros do fluido", "流体パラメータ"],
    "Régimen dinámico" => ["Dynamic regime", "Regime dinâmico", "動的特性"],
    "Volante flexible" => ["Flexible flywheel", "Volante flexível", "柔軟フライホイール"],
    "Accesorios neumáticos" => ["Pneumatic accessories", "Acessórios pneumáticos", "空気圧アクセサリ"],
    "TOBERA–ALETA" => ["NOZZLE–FLAPPER", "BOCAL–PALHETA", "ノズル–フラッパ"],
    "TOBERA + FUELLE" => ["NOZZLE + BELLOWS", "BOCAL + FOLES", "ノズル + ベローズ"],
    "FUELLE" => ["BELLOWS", "FOLES", "ベローズ"],
    "SIN ACCESORIOS" => ["NO ACCESSORIES", "SEM ACESSÓRIOS", "アクセサリなし"],

    // Parámetros -----------------------------------------------------------
    "Amplitud" => ["Amplitude", "Amplitude", "振幅"],
    "Frecuencia" => ["Frequency", "Frequência", "周波数"],
    "Ganancia proporcional" => ["Proportional gain", "Ganho proporcional", "比例ゲイン"],
    "Ganancia integral" => ["Integral gain", "Ganho integral", "積分ゲイン"],
    "Ganancia derivativa" => ["Derivative gain", "Ganho derivativo", "微分ゲイン"],
    "Filtro derivativo" => ["Derivative filter", "Filtro derivativo", "微分フィルタ"],
    "Compensador" => ["Compensator", "Compensador", "補償器"],
    "Ganancia" => ["Gain", "Ganho", "ゲイン"],
    "Cero" => ["Zero", "Zero", "零点"],
    "Polo" => ["Pole", "Polo", "極"],
    "Límite inferior" => ["Lower limit", "Limite inferior", "下限"],
    "Límite superior" => ["Upper limit", "Limite superior", "上限"],
    "Resistencia" => ["Resistance", "Resistência", "抵抗"],
    "Resistencia de fuente" => ["Source resistance", "Resistência da fonte", "電源抵抗"],
    "Resistencia de carga" => ["Load resistance", "Resistência de carga", "負荷抵抗"],
    "Inductancia" => ["Inductance", "Indutância", "インダクタンス"],
    "Capacitancia" => ["Capacitance", "Capacitância", "キャパシタンス"],
    "Masa" => ["Mass", "Massa", "質量"],
    "Resorte" => ["Spring", "Mola", "ばね"],
    "Amortiguador" => ["Damper", "Amortecedor", "ダンパ"],
    "Inercia rotor" => ["Rotor inertia", "Inércia do rotor", "ローター慣性"],
    "Inercia carga" => ["Load inertia", "Inércia da carga", "負荷慣性"],
    "Rigidez eje" => ["Shaft stiffness", "Rigidez do eixo", "軸剛性"],
    "Amortiguación eje" => ["Shaft damping", "Amortecimento do eixo", "軸減衰"],
    "Fricción carga" => ["Load friction", "Atrito da carga", "負荷摩擦"],
    "Fricción viscosa" => ["Viscous friction", "Atrito viscoso", "粘性摩擦"],
    "Constante eléctrica" => ["Electrical constant", "Constante elétrica", "電気定数"],
    "Constante de par" => ["Torque constant", "Constante de torque", "トルク定数"],
    "Restrictor fijo" => ["Fixed restrictor", "Restritor fixo", "固定絞り"],
    "Resistencia de tobera" => ["Nozzle resistance", "Resistência do bocal", "ノズル抵抗"],
    "Capacidad intermedia" => ["Intermediate capacitance", "Capacitância intermediária", "中間容量"],
    "Área efectiva" => ["Effective area", "Área efetiva", "有効面積"],
    "Rigidez" => ["Stiffness", "Rigidez", "剛性"],
    "Amortiguamiento" => ["Damping", "Amortecimento", "減衰"],
    "Masa móvil" => ["Moving mass", "Massa móvel", "可動質量"],
    "Resistencia al flujo" => ["Flow resistance", "Resistência ao fluxo", "流動抵抗"],
    "Inertancia" => ["Inertance", "Inertância", "イナータンス"],
    "Carga resistiva en la salida" => ["Resistive load at the output", "Carga resistiva na saída", "出力に抵抗負荷"],
    "Fuga / carga en la salida" => ["Leak / load at the output", "Fuga / carga na saída", "出力の漏れ / 負荷"],
    "Saturar esfuerzo de control" => ["Saturate control effort", "Saturar esforço de controle", "操作量を飽和"],
    "Anti-windup condicional al saturar" => ["Conditional anti-windup on saturation", "Anti-windup condicional ao saturar", "飽和時の条件付きアンチワインドアップ"],
    "Subamortiguado" => ["Underdamped", "Subamortecido", "不足減衰"],
    "Crítico" => ["Critically damped", "Crítico", "臨界減衰"],
    "Sobreamortiguado" => ["Overdamped", "Superamortecido", "過減衰"],

    // Comunes --------------------------------------------------------------
    "Entrada" => ["Input", "Entrada", "入力"],
    "Salida" => ["Output", "Saída", "出力"],
    "Referencia" => ["Reference", "Referência", "目標値"],
    "Sensor" => ["Sensor", "Sensor", "センサー"],
    "Controlador" => ["Controller", "Controlador", "制御器"],
    "Planta" => ["Plant", "Planta", "プラント"],
    "Ganancia DC" => ["DC gain", "Ganho DC", "DCゲイン"],
    "Estabilidad" => ["Stability", "Estabilidade", "安定性"],
    "estable" => ["stable", "estável", "安定"],
    "inestable" => ["unstable", "instável", "不安定"],
    "Margen fase (H=1)" => ["Phase margin (H=1)", "Margem de fase (H=1)", "位相余裕 (H=1)"],
    "Margen ganancia (H=1)" => ["Gain margin (H=1)", "Margem de ganho (H=1)", "ゲイン余裕 (H=1)"],
    "Sensores genéricos" => ["Generic sensors", "Sensores genéricos", "汎用センサー"],
    "Lazo cerrado" => ["Closed loop", "Malha fechada", "閉ループ"],
    "Sistema activo en miniatura" => ["Active system thumbnail", "Sistema ativo em miniatura", "アクティブシステムの縮図"],
    "Monitor en vivo" => ["Live monitor", "Monitor ao vivo", "ライブモニター"],
    "adquiriendo datos…" => ["acquiring data…", "adquirindo dados…", "データ取得中…"],
    "Activar PID" => ["Enable PID", "Ativar PID", "PIDを有効化"],
    "SIN CONTROL" => ["NO CONTROL", "SEM CONTROLE", "制御なし"],
    "Lado a lado" => ["Side by side", "Lado a lado", "並べて表示"],
    "Apilado" => ["Stacked", "Empilhado", "上下に表示"],
    "DISTRIBUCIÓN" => ["LAYOUT", "DISTRIBUIÇÃO", "配置"],
    "VENTANA" => ["WINDOW", "JANELA", "時間窓"],
    "Esfuerzo" => ["Effort", "Esforço", "操作量"],
    "Entrada / referencia" => ["Input / reference", "Entrada / referência", "入力 / 目標値"],
    "u de control" => ["control u", "u de controle", "制御入力 u"],
    "Lazo de control" => ["Control loop", "Malha de controle", "制御ループ"],
    "Planta excitada directamente · réplica espejo en tiempo real" => [
        "Plant driven directly · real-time mirror copy",
        "Planta excitada diretamente · réplica espelho em tempo real",
        "プラントを直接励振 · リアルタイムミラー"
    ],
    "Sin controlador: la planta sigue la excitación" => [
        "No controller: the plant follows the excitation",
        "Sem controlador: a planta segue a excitação",
        "制御器なし: プラントは励振に追従"
    ],
    "La excitación entra directamente en la planta. No hay realimentación." => [
        "The excitation drives the plant directly. There is no feedback.",
        "A excitação entra diretamente na planta. Não há realimentação.",
        "励振はプラントに直接入力されます。フィードバックはありません。"
    ],
    "Referencia, comparador, controlador, planta y sensor en la realimentación." => [
        "Reference, comparator, controller, plant and sensor in the feedback path.",
        "Referência, comparador, controlador, planta e sensor na realimentação.",
        "目標値、比較器、制御器、プラント、センサーからなるフィードバック系。"
    ],

    // Lanzador -------------------------------------------------------------
    "Elige el tipo de sistema" => ["Choose the system type", "Escolha o tipo de sistema", "システムの種類を選択"],
    "Cada laboratorio simula un modelo físico, calcula su función de transferencia y permite construir el sistema arrastrando componentes sobre el lienzo." => [
        "Each lab simulates a physical model, computes its transfer function and lets you build the system by dragging components onto the canvas.",
        "Cada laboratório simula um modelo físico, calcula sua função de transferência e permite construir o sistema arrastando componentes para a tela.",
        "各ラボは物理モデルをシミュレーションし、伝達関数を計算し、キャンバスに部品をドラッグして系を構築できます。"
    ],
    "CÓMO EMPEZAR" => ["HOW TO START", "COMO COMEÇAR", "はじめかた"],
    "1. Elige un sistema · 2. Arrastra un componente al lienzo · 3. Ajusta la excitación y los parámetros · 4. Revisa el análisis dinámico" => [
        "1. Pick a system · 2. Drag a component onto the canvas · 3. Tune excitation and parameters · 4. Check the dynamic analysis",
        "1. Escolha um sistema · 2. Arraste um componente para a tela · 3. Ajuste a excitação e os parâmetros · 4. Veja a análise dinâmica",
        "1. 系を選ぶ · 2. 部品をキャンバスへドラッグ · 3. 励振とパラメータを調整 · 4. 動的解析を確認"
    ],
    "Atajos: 1–5 abren un laboratorio · H vuelve al inicio · Espacio pausa · R reinicia. También puedes abrir directamente con --lab rlc|mas|motor|neumatico|hidraulico." => [
        "Shortcuts: 1–5 open a lab · H returns home · Space pauses · R resets. You can also launch with --lab rlc|mas|motor|neumatico|hidraulico.",
        "Atalhos: 1–5 abrem um laboratório · H volta ao início · Espaço pausa · R reinicia. Também pode abrir com --lab rlc|mas|motor|neumatico|hidraulico.",
        "ショートカット: 1–5でラボ · Hでホーム · スペースで一時停止 · Rでリセット。--lab rlc|mas|motor|neumatico|hidraulico でも起動できます。"
    ],
    "5 LABORATORIOS" => ["5 LABS", "5 LABORATÓRIOS", "5つのラボ"],
    "ANÁLISIS" => ["ANALYSIS", "ANÁLISE", "解析"],
    "DRAG & DROP" => ["DRAG & DROP", "ARRASTAR E SOLTAR", "ドラッグ & ドロップ"],
    "ABRIR  →" => ["OPEN  →", "ABRIR  →", "開く  →"],

    // Detalles de las vistas ----------------------------------------------
    "● EN VIVO" => ["● LIVE", "● AO VIVO", "● ライブ"],
    "● LAZO ESTABLE" => ["● LOOP STABLE", "● MALHA ESTÁVEL", "● ループ安定"],
    "● LAZO INESTABLE" => ["● LOOP UNSTABLE", "● MALHA INSTÁVEL", "● ループ不安定"],
    "● EN PAUSA" => ["● PAUSED", "● EM PAUSA", "● 一時停止"],
    "Lazo abierto y lazo de control ejecutándose a la vez sobre la misma planta y la misma excitación." => [
        "Open loop and control loop running together on the same plant and excitation.",
        "Malha aberta e malha de controle rodando juntas na mesma planta e excitação.",
        "開ループと制御ループを同じプラント・同じ励振で同時に実行。"
    ],
    "· la configuración es un espejo de Sistemas dinámicos" => [
        "· settings mirror Dynamic systems",
        "· a configuração espelha Sistemas dinâmicos",
        "· 設定は動的システムとミラー共有"
    ],
    "El controlador está en lazo abierto. Activa PID o adelanto/atraso para ver el esfuerzo de control y cerrar el lazo." => [
        "The controller is in open loop. Enable PID or lead/lag to see the control effort and close the loop.",
        "O controlador está em malha aberta. Ative PID ou avanço/atraso para ver o esforço de controle e fechar a malha.",
        "制御器は開ループです。PIDまたは進み/遅れを有効にして操作量を確認し、ループを閉じてください。"
    ],
    "H_s(s) es el sensor seleccionado. El análisis de la pestaña Control usa realimentación unitaria (H_s=1)." => [
        "H_s(s) is the selected sensor. The Control tab analysis uses unity feedback (H_s=1).",
        "H_s(s) é o sensor selecionado. A análise da aba Controle usa realimentação unitária (H_s=1).",
        "H_s(s) は選択したセンサーです。制御タブの解析は単位フィードバック (H_s=1) を使います。"
    ],
    "Selecciona el bloque de realimentación. Nombres técnicos genéricos e iconos vectoriales originales." => [
        "Pick the feedback block. Generic technical names and original vector icons.",
        "Escolha o bloco de realimentação. Nomes técnicos genéricos e ícones vetoriais originais.",
        "フィードバックブロックを選択。汎用的な技術名とオリジナルのベクターアイコン。"
    ],
    "Biblioteca didáctica: no se incluyen marcas, datasheets ni recursos de terceros." => [
        "Educational library: no brands, datasheets or third-party assets.",
        "Biblioteca didática: sem marcas, datasheets ou recursos de terceiros.",
        "教育用ライブラリ: ブランド、データシート、第三者素材は含みません。"
    ],
    "Ganancia del sensor" => ["Sensor gain", "Ganho do sensor", "センサーゲイン"],
    "Constante de tiempo" => ["Time constant", "Constante de tempo", "時定数"],
    "Ancho de banda" => ["Bandwidth", "Largura de banda", "帯域幅"],
    "RECOMENDADO" => ["RECOMMENDED", "RECOMENDADO", "推奨"],
    "Componentes" => ["Components", "Componentes", "コンポーネント"],
    "conecta el sensor para ver la señal" => [
        "connect the sensor to see the signal",
        "conecte o sensor para ver o sinal",
        "センサーを接続すると信号を表示"
    ],
    "edita num/den en potencias descendentes de s" => [
        "edit num/den in descending powers of s",
        "edite num/den em potências decrescentes de s",
        "s の降べき順で num/den を編集"
    ],
    "Aplicar P(s)" => ["Apply P(s)", "Aplicar P(s)", "P(s) を適用"],
    "Restablecer" => ["Reset", "Restabelecer", "リセット"],
    "REALIMENTACIÓN CON SENSOR · arrastra, conecta y edita" => [
        "SENSOR FEEDBACK · drag, connect and edit",
        "REALIMENTAÇÃO COM SENSOR · arraste, conecte e edite",
        "センサーフィードバック · ドラッグ・接続・編集"
    ],
    "consigna" => ["setpoint", "consigna", "目標値"],
    "Lazo abierto, lazo cerrado y biblioteca de sensores genéricos. Diseño vectorial original." => [
        "Open loop, closed loop and a library of generic sensors. Original vector design.",
        "Malha aberta, malha fechada e biblioteca de sensores genéricos. Design vetorial original.",
        "開ループ、閉ループ、汎用センサーライブラリ。オリジナルのベクター設計。"
    ],
    "lazo cerrado con realimentación unitaria" => [
        "closed loop with unity feedback",
        "malha fechada com realimentação unitária",
        "単位フィードバックの閉ループ"
    ],
    "P(s) · editada" => ["P(s) · edited", "P(s) · editada", "P(s) · 編集済み"],
    "y(t) · salida de planta (pre-realimentación)" => [
        "y(t) · plant output (pre-feedback)",
        "y(t) · saída da planta (pré-realimentação)",
        "y(t) · プラント出力 (フィードバック前)"
    ],
    "y_m(t) · salida del sensor (post-realimentación)" => [
        "y_m(t) · sensor output (post-feedback)",
        "y_m(t) · saída do sensor (pós-realimentação)",
        "y_m(t) · センサー出力 (フィードバック後)"
    ],
}

// ---------------------------------------------------------------------------
// Idiomas añadidos en la 0.5.0: finés, chino, alemán y coreano.
//
// Se mantienen en una tabla aparte para no reescribir las ~200 entradas
// originales. Las claves sin traducción caen al inglés (y de ahí al español).
// ---------------------------------------------------------------------------

macro_rules! translations_ext {
    ($($es:expr => [$fi:expr, $zh:expr, $de:expr, $ko:expr]),* $(,)?) => {
        fn ext_translate(lang: Lang, key: &str) -> Option<&'static str> {
            match lang {
                Lang::Fi => match key { $($es => Some($fi),)* _ => None },
                Lang::Zh => match key { $($es => Some($zh),)* _ => None },
                Lang::De => match key { $($es => Some($de),)* _ => None },
                Lang::Ko => match key { $($es => Some($ko),)* _ => None },
                _ => None,
            }
        }
    };
}

translations_ext! {
    // Navegación y cabecera ------------------------------------------------
    "Sistemas dinámicos" => ["Dynaamiset järjestelmät", "动态系统", "Dynamische Systeme", "동적 시스템"],
    "Osciloscopio y control" => ["Oskilloskooppi ja säätö", "示波器与控制", "Oszilloskop und Regelung", "오실로스코프 및 제어"],
    "Diagrama de bloques" => ["Lohkokaavio", "方块图", "Blockdiagramm", "블록 선도"],
    "VISTA" => ["NÄKYMÄ", "视图", "ANSICHT", "보기"],
    "IDIOMA" => ["KIELI", "语言", "SPRACHE", "언어"],
    "LABORATORIO" => ["LABORATORIO", "实验室", "LABOR", "실험실"],
    "EN VIVO" => ["LIVE", "实时", "LIVE", "라이브"],
    "EN PAUSA" => ["TAUKO", "已暂停", "PAUSE", "일시정지"],
    "PAUSA" => ["TAUKO", "暂停", "PAUSE", "일시정지"],
    "VEL." => ["NOP.", "速度", "GESCHW.", "속도"],
    "Sistema activo" => ["Aktiivinen järjestelmä", "活动系统", "Aktives System", "활성 시스템"],
    "Sistema activo · espejo" => ["Aktiivinen järjestelmä · peili", "活动系统 · 镜像", "Aktives System · Spiegel", "활성 시스템 · 미러"],
    "● ESTABLE" => ["● VAKAA", "● 稳定", "● STABIL", "● 안정"],
    "● MARGINAL" => ["● MARGINAALINEN", "● 临界", "● GRENZSTABIL", "● 임계"],
    "● INESTABLE" => ["● EPAVAKAA", "● 不稳定", "● INSTABIL", "● 불안정"],
    "Volver al menú de inicio (H)" => ["Takaisin aloitusvalikkoon (H)", "返回主菜单 (H)", "Zurück zum Startmenü (H)", "시작 메뉴로 돌아가기 (H)"],
    "LABORATORIO INTERACTIVO DE SISTEMAS DINÁMICOS" => [
        "VUOROVAIKUTTEINEN DYNAMIIKAN LABORATORIO",
        "交互式动态系统实验室",
        "INTERAKTIVES LABOR FÜR DYNAMISCHE SYSTEME",
        "대화형 동적 시스템 실험실"
    ],
    "LABORATORIO DE SISTEMAS DINÁMICOS" => [
        "DYNAMIIKAN LABORATORIO",
        "动态系统实验室",
        "LABOR FÜR DYNAMISCHE SYSTEME",
        "동적 시스템 실험실"
    ],

    // Laboratorios ---------------------------------------------------------
    "Circuito RLC" => ["RLC-piiri", "RLC 电路", "RLC-Schaltung", "RLC 회로"],
    "Masa–resorte" => ["Massa–jousi", "质量–弹簧", "Masse–Feder", "질량–스프링"],
    "Motor DC" => ["DC-moottori", "直流电机", "Gleichstrommotor", "DC 모터"],
    "Sistema neumático" => ["Pneumaattinen järjestelmä", "气动系统", "Pneumatisches System", "공압 시스템"],
    "Sistema hidráulico" => ["Hydraulinen järjestelmä", "液压系统", "Hydraulisches System", "유압 시스템"],
    "Péndulo" => ["Heiluri", "摆", "Pendel", "진자"],
    "Péndulo simple" => ["Yksinkertainen heiluri", "单摆", "Einfaches Pendel", "단진자"],
    "Péndulo invertido" => ["Käänteisheiluri", "倒立摆", "Invertiertes Pendel", "도립 진자"],
    "M.A.S." => ["H.V.L.", "简谐运动", "S.H.M.", "단진동"],
    "Neumático" => ["Pneumaattinen", "气动", "Pneumatisch", "공압"],
    "Hidráulico" => ["Hydraulinen", "液压", "Hydraulisch", "유압"],
    "Simple e invertido · Taylor" => ["Yksinkertainen ja käänteinen · Taylor", "单摆与倒立 · 泰勒", "Einfach und invertiert · Taylor", "단진자·도립 · 테일러"],
    "Red escalera R–L–C" => ["R–L–C-tikapuukytkentä", "R–L–C 梯形网络", "R–L–C-Leiternetzwerk", "R–L–C 래더 회로"],
    "Cadena mecánica acoplada" => ["Kytketty mekaaninen ketju", "耦合机械链", "Gekoppelte mechanische Kette", "결합 기계계"],
    "Armadura + inercia" => ["Ankkuri + inertia", "电枢 + 惯性", "Anker + Trägheit", "전기자 + 관성"],
    "Aire comprimido · R–L–C" => ["Paineilma · R–L–C", "压缩空气 · R–L–C", "Druckluft · R–L–C", "압축공기 · R–L–C"],
    "Aceite a presión · R–L–C" => ["Paineöljy · R–L–C", "压力油 · R–L–C", "Drucköl · R–L–C", "가압유 · R–L–C"],

    // Excitación -----------------------------------------------------------
    "Escalón" => ["Askel", "阶跃", "Sprung", "스텝"],
    "Senoidal" => ["Sini", "正弦", "Sinus", "정현파"],
    "Cuadrada" => ["Kanttiaalto", "方波", "Rechteck", "구형파"],
    "Triangular" => ["Kolmioaalto", "三角波", "Dreieck", "삼각파"],

    // Control --------------------------------------------------------------
    "Lazo abierto" => ["Avoin silmukka", "开环", "Offener Regelkreis", "개루프"],
    "Adelanto/Atraso" => ["Johto/Viive", "超前/滞后", "Vorhalt/Verzögerung", "진상/지상"],
    "ABIERTO" => ["AVOIN", "开", "OFFEN", "개방"],
    "Adelanto" => ["Johto", "超前", "Vorhalt", "진상"],
    "Atraso" => ["Viive", "滞后", "Verzögerung", "지상"],

    // Análisis -------------------------------------------------------------
    "Análisis dinámico" => ["Dynaaminen analyysi", "动态分析", "Dynamische Analyse", "동적 해석"],
    "Modelo" => ["Malli", "模型", "Modell", "모델"],
    "Polos" => ["Navat", "极点", "Pole", "극점"],
    "Estado" => ["Tila", "状态", "Zustand", "상태"],
    "Discreto" => ["Diskreetti", "离散", "Diskret", "이산"],
    "Ensayo" => ["Testi", "测试", "Test", "시험"],
    "Control" => ["Säätö", "控制", "Regelung", "제어"],

    // Parámetros y secciones ----------------------------------------------
    "Excitación" => ["Heräte", "激励", "Anregung", "여기"],
    "Regulación" => ["Säätö", "调节", "Regelung", "조절"],
    "Estructura" => ["Rakenne", "结构", "Struktur", "구조"],
    "Amplitud" => ["Amplitudi", "幅度", "Amplitude", "진폭"],
    "Frecuencia" => ["Taajuus", "频率", "Frequenz", "주파수"],
    "Masa" => ["Massa", "质量", "Masse", "질량"],
    "Gravedad" => ["Painovoima", "重力", "Schwerkraft", "중력"],
    "Longitud" => ["Pituus", "长度", "Länge", "길이"],
    "Amortiguamiento" => ["Vaimennus", "阻尼", "Dämpfung", "감쇠"],
    "Rigidez" => ["Jäykkyys", "刚度", "Steifigkeit", "강성"],
    "Ganancia" => ["Vahvistus", "增益", "Verstärkung", "이득"],
    "Serie de Taylor" => ["Taylorin sarja", "泰勒级数", "Taylor-Reihe", "테일러 급수"],
    "Perturbación" => ["Häiriö", "扰动", "Störung", "외란"],
    "Modo" => ["Tila", "模式", "Modus", "모드"],
    "Sin perturbación" => ["Ei häiriötä", "无扰动", "Keine Störung", "외란 없음"],
    "Impulso" => ["Impulssi", "冲激", "Impuls", "임펄스"],
    "Parámetros del péndulo" => ["Heilurin parametrit", "摆的参数", "Pendelparameter", "진자 파라미터"],
    "Parámetros del carro–péndulo" => ["Kärry–heilurin parametrit", "台车–摆的参数", "Wagen–Pendel-Parameter", "카트–진자 파라미터"],
    "Masa del carro" => ["Kärryn massa", "台车质量", "Wagenmasse", "카트 질량"],
    "Masa del péndulo" => ["Heilurin massa", "摆质量", "Pendelmasse", "진자 질량"],
    "Longitud del péndulo" => ["Heilurin pituus", "摆长", "Pendellänge", "진자 길이"],
    "Fricción del carro" => ["Kärryn kitka", "台车摩擦", "Wagenreibung", "카트 마찰"],
    "Fricción del pivote" => ["Nivelen kitka", "支点摩擦", "Drehpunktreibung", "피벗 마찰"],
    "Amplitud de la perturbación" => ["Häiriön amplitudi", "扰动幅度", "Störungsamplitude", "외란 진폭"],
    "Frecuencia de la perturbación" => ["Häiriön taajuus", "扰动频率", "Störungsfrequenz", "외란 주파수"],
    "Perturbar" => ["Häiritse", "施加扰动", "Stören", "외란 인가"],

    // Comunes --------------------------------------------------------------
    "Entrada" => ["Tulo", "输入", "Eingang", "입력"],
    "Salida" => ["Lähtö", "输出", "Ausgang", "출력"],
    "Referencia" => ["Ohjearvo", "参考", "Referenz", "기준값"],
    "Sensor" => ["Anturi", "传感器", "Sensor", "센서"],
    "Controlador" => ["Säädin", "控制器", "Regler", "제어기"],
    "Planta" => ["Prosessi", "被控对象", "Regelstrecke", "플랜트"],
    "Ganancia DC" => ["DC-vahvistus", "直流增益", "DC-Verstärkung", "DC 이득"],
    "Estabilidad" => ["Stabiilius", "稳定性", "Stabilität", "안정성"],
    "estable" => ["vakaa", "稳定", "stabil", "안정"],
    "inestable" => ["epävakaa", "不稳定", "instabil", "불안정"],
    "Lazo cerrado" => ["Suljettu silmukka", "闭环", "Geschlossener Regelkreis", "폐루프"],
    "Monitor en vivo" => ["Reaaliaikanäyttö", "实时监视", "Live-Monitor", "라이브 모니터"],
    "SIN CONTROL" => ["EI SÄÄTÖÄ", "无控制", "OHNE REGELUNG", "제어 없음"],
    "Esfuerzo" => ["Ohjausponnistus", "控制量", "Stellgröße", "조작량"],
    "Entrada / referencia" => ["Tulo / ohjearvo", "输入 / 参考", "Eingang / Referenz", "입력 / 기준값"],
    "u de control" => ["säätö u", "控制 u", "Stellgröße u", "제어 입력 u"],
    "Lazo de control" => ["Säätösilmukka", "控制回路", "Regelkreis", "제어 루프"],
    "Activar PID" => ["Käynnistä PID", "启用 PID", "PID aktivieren", "PID 활성화"],
    "Lado a lado" => ["Vierekkäin", "并排", "Nebeneinander", "나란히"],
    "Apilado" => ["Pinottu", "堆叠", "Gestapelt", "겹쳐서"],
    "DISTRIBUCIÓN" => ["ASETTELU", "布局", "ANORDNUNG", "배치"],
    "VENTANA" => ["IKKUNA", "窗口", "FENSTER", "시간창"],

    // Lanzador -------------------------------------------------------------
    "Elige el tipo de sistema" => ["Valitse järjestelmätyyppi", "选择系统类型", "Systemtyp wählen", "시스템 유형 선택"],
    "CÓMO EMPEZAR" => ["ALOITUSOHJE", "如何开始", "ERSTE SCHRITTE", "시작 방법"],
    "ABRIR  →" => ["AVAA  →", "打开 →", "ÖFFNEN  →", "열기 →"],
    "DRAG & DROP" => ["VEDÄ & PUDOTA", "拖放", "ZIEHEN & ABLEGEN", "드래그 & 드롭"],
    "ANÁLISIS" => ["ANALYYSI", "分析", "ANALYSE", "해석"],
    "5 LABORATORIOS" => ["5 LABORATORIOTA", "5 个实验室", "5 LABORE", "5개 실험실"],

    // Detalles -------------------------------------------------------------
    "● EN VIVO" => ["● LIVE", "● 实时", "● LIVE", "● 라이브"],
    "● LAZO ESTABLE" => ["● VAKAA SILMUKKA", "● 回路稳定", "● STABILER KREIS", "● 루프 안정"],
    "● LAZO INESTABLE" => ["● EPAVAKAA SILMUKKA", "● 回路不稳定", "● INSTABILER KREIS", "● 루프 불안정"],
    "● EN PAUSA" => ["● TAUKO", "● 已暂停", "● PAUSE", "● 일시정지"],
    "Restablecer" => ["Palauta", "重置", "Zurücksetzen", "재설정"],
    "RECOMENDADO" => ["SUOSITELTU", "推荐", "EMPFOHLEN", "권장"],
    "Componentes" => ["Komponentit", "组件", "Komponenten", "컴포넌트"],
}
