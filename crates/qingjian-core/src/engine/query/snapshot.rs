/// 上一次查询留给上屏对照的摘要：上屏时才知道选了什么，查询时才知道看到了什么，两头在这里接上。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct QuerySnapshot {
    /// 查询时的作用域（原始键）。
    pub scope: String,

    /// 整段的切分（`'` 连接），纠错生效时是纠正后的。
    pub pinyin: String,

    /// 候选文本按顺序（只留前面一段，够定位选了第几个；已滤掉通讯录隐私名字）。
    pub candidates: Vec<String>,

    /// 实际排在首位的候选是否是通讯录隐私名字：为真时 `candidates[0]` 实为第 2 位，不得把它当成被跳过的首位。
    pub lead_is_private: bool,

    /// 排在最前的整句（整句或纯汉字生成整句），用来判断上屏的是不是用户另挑的备选整句。
    pub lead_sentence: Option<String>,
}

impl QuerySnapshot {
    /// 最多留多少条候选文本来定位「选了第几个」。
    pub const MAX_CANDIDATES: usize = 32;
}
