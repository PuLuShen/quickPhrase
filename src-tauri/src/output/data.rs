use lazy_static::lazy_static;
use sysinfo::System;

// 缓存系统总内存（GB），该值在运行期间基本不变，避免每次展开变量都调用昂贵的 System::new_all()
lazy_static! {
    pub static ref MEMORY_TOTAL_GB: f64 = {
        let mut sys = System::new();
        sys.refresh_memory();
        sys.total_memory() as f64 / (1024.0 * 1024.0 * 1024.0)
    };
}

/// 允许访问的环境变量白名单
pub const ALLOWED_ENV_VARS: &[&str] = &[
    "HOME",
    "USER",
    "USERNAME",
    "PATH",
    "TEMP",
    "TMP",
    "LANG",
    "PWD",
    "SHELL",
];

/// 常见颜色名称数组
pub const COLOR_NAMES: &[&str] = &[
    "AliceBlue", "AntiqueWhite", "Aqua", "Aquamarine", "Azure",
    "Beige", "Bisque", "Black", "BlanchedAlmond", "Blue",
    "BlueViolet", "Brown", "BurlyWood", "CadetBlue", "Chartreuse",
    "Chocolate", "Coral", "CornflowerBlue", "Cornsilk", "Crimson",
    "Cyan", "DarkBlue", "DarkCyan", "DarkGoldenRod", "DarkGray",
    "DarkGreen", "DarkKhaki", "DarkMagenta", "DarkOliveGreen", "DarkOrange",
    "DarkOrchid", "DarkRed", "DarkSalmon", "DarkSeaGreen", "DarkSlateBlue",
    "DarkSlateGray", "DarkTurquoise", "DarkViolet", "DeepPink", "DeepSkyBlue",
    "DimGray", "DodgerBlue", "FireBrick", "FloralWhite", "ForestGreen",
    "Fuchsia", "Gainsboro", "GhostWhite", "Gold", "GoldenRod",
    "Gray", "Green", "GreenYellow", "HoneyDew", "HotPink",
    "IndianRed", "Indigo", "Ivory", "Khaki", "Lavender",
    "LavenderBlush", "LawnGreen", "LemonChiffon", "LightBlue", "LightCoral",
    "LightCyan", "LightGoldenRodYellow", "LightGray", "LightGreen", "LightPink",
    "LightSalmon", "LightSeaGreen", "LightSkyBlue", "LightSlateGray", "LightSteelBlue",
    "LightYellow", "Lime", "LimeGreen", "Linen", "Magenta",
    "Maroon", "MediumAquaMarine", "MediumBlue", "MediumOrchid", "MediumPurple",
    "MediumSeaGreen", "MediumSlateBlue", "MediumSpringGreen", "MediumTurquoise", "MediumVioletRed",
    "MidnightBlue", "MintCream", "MistyRose", "Moccasin", "NavajoWhite",
    "Navy", "OldLace", "Olive", "OliveDrab", "Orange",
    "OrangeRed", "Orchid", "PaleGoldenRod", "PaleGreen", "PaleTurquoise",
    "PaleVioletRed", "PapayaWhip", "PeachPuff", "Peru", "Pink",
    "Plum", "PowderBlue", "Purple", "RebeccaPurple", "Red",
    "RosyBrown", "RoyalBlue", "SaddleBrown", "Salmon", "SandyBrown",
    "SeaGreen", "SeaShell", "Sienna", "Silver", "SkyBlue",
    "SlateBlue", "SlateGray", "Snow", "SpringGreen", "SteelBlue",
    "Tan", "Teal", "Thistle", "Tomato", "Turquoise",
    "Violet", "Wheat", "White", "WhiteSmoke", "Yellow", "YellowGreen"
];

// ========== 人物信息数据 ==========

/// 中文姓氏（常见姓氏）
pub const CN_SURNAMES: &[&str] = &[
    "王", "李", "张", "刘", "陈", "杨", "黄", "赵", "周", "吴",
    "徐", "孙", "马", "朱", "胡", "郭", "何", "高", "林", "罗",
    "郑", "梁", "谢", "宋", "唐", "许", "韩", "冯", "邓", "曹",
    "彭", "曾", "萧", "田", "董", "袁", "潘", "于", "蒋", "蔡",
    "余", "杜", "叶", "程", "苏", "魏", "吕", "丁", "任", "沈",
    "姚", "卢", "姜", "崔", "钟", "谭", "陆", "汪", "范", "金",
    "石", "廖", "贾", "夏", "韦", "付", "方", "白", "邹", "孟",
    "熊", "秦", "邱", "江", "尹", "薛", "闫", "段", "雷", "侯",
    "龙", "史", "陶", "黎", "贺", "顾", "毛", "郝", "龚", "邵",
    "万", "钱", "严", "覃", "武", "戴", "莫", "孔", "向", "汤"
];

/// 中文男名
pub const CN_MALE_NAMES: &[&str] = &[
    "伟", "强", "磊", "洋", "勇", "军", "杰", "涛", "超", "明",
    "刚", "平", "辉", "鹏", "华", "飞", "鑫", "波", "斌", "宇",
    "浩", "凯", "健", "俊", "帅", "晨", "博", "文", "志", "永",
    "林", "建", "国", "新", "海", "龙", "天", "宏", "子轩", "浩然",
    "宇轩", "子豪", "浩宇", "博文", "子墨", "嘉豪", "俊豪", "天佑",
    "皓轩", "子健", "明轩", "俊杰", "子杰", "嘉伟", "志远",
    "建国", "国强", "志强", "建华", "建军", "国平", "志伟", "建新",
    "文博", "思远", "智渊", "明哲", "致远", "俊熙", "皓阳", "子睿"
];

/// 中文女名
pub const CN_FEMALE_NAMES: &[&str] = &[
    "芳", "娜", "敏", "静", "丽", "艳", "娟", "霞", "秀英", "玉兰",
    "桂英", "秀珍", "婷", "雪", "慧", "玲", "燕", "萍", "红", "梅",
    "琳", "倩", "颖", "薇", "莉", "蕾", "洁", "瑶", "璐", "欣",
    "怡", "悦", "雯", "萱", "彤", "妍", "馨", "月", "雨", "诗",
    "思", "梦", "雅", "佳", "依", "涵", "晴", "露", "竹", "琴",
    "子涵", "欣怡", "子萱", "雨涵", "可馨", "诗涵", "雅婷", "梓涵",
    "一诺", "思涵", "雨萱", "欣悦", "梦琪", "若曦", "雨欣", "静怡",
    "思琪", "佳怡", "诗琪", "梦瑶", "雨桐", "紫萱", "子怡", "雅琳"
];

/// 英文名（男性）
pub const EN_MALE_FIRST_NAMES: &[&str] = &[
    "James", "John", "Robert", "Michael", "William", "David", "Richard", "Joseph",
    "Thomas", "Christopher", "Charles", "Daniel", "Matthew", "Anthony", "Mark",
    "Donald", "Steven", "Paul", "Andrew", "Joshua", "Kenneth", "Kevin", "Brian",
    "George", "Timothy", "Ronald", "Edward", "Jason", "Jeffrey", "Ryan",
    "Jacob", "Gary", "Nicholas", "Eric", "Jonathan", "Stephen", "Larry", "Justin",
    "Scott", "Brandon", "Benjamin", "Samuel", "Raymond", "Gregory", "Frank",
    "Alexander", "Patrick", "Jack", "Dennis", "Jerry", "Tyler", "Aaron", "Jose"
];

/// 英文名（女性）
pub const EN_FEMALE_FIRST_NAMES: &[&str] = &[
    "Mary", "Patricia", "Jennifer", "Linda", "Elizabeth", "Barbara", "Susan",
    "Jessica", "Sarah", "Karen", "Lisa", "Nancy", "Betty", "Margaret", "Sandra",
    "Ashley", "Kimberly", "Emily", "Donna", "Michelle", "Dorothy", "Carol",
    "Amanda", "Melissa", "Deborah", "Stephanie", "Rebecca", "Sharon", "Laura",
    "Cynthia", "Kathleen", "Amy", "Angela", "Shirley", "Anna", "Brenda", "Pamela",
    "Emma", "Nicole", "Helen", "Samantha", "Katherine", "Christine", "Debra",
    "Rachel", "Carolyn", "Janet", "Catherine", "Maria", "Heather", "Diane", "Ruth"
];

/// 英文姓氏
pub const EN_LAST_NAMES: &[&str] = &[
    "Smith", "Johnson", "Williams", "Brown", "Jones", "Garcia", "Miller", "Davis",
    "Rodriguez", "Martinez", "Hernandez", "Lopez", "Gonzalez", "Wilson", "Anderson",
    "Thomas", "Taylor", "Moore", "Jackson", "Martin", "Lee", "Perez", "Thompson",
    "White", "Harris", "Sanchez", "Clark", "Ramirez", "Lewis", "Robinson",
    "Walker", "Young", "Allen", "King", "Wright", "Scott", "Torres", "Nguyen",
    "Hill", "Flores", "Green", "Adams", "Nelson", "Baker", "Hall", "Rivera",
    "Campbell", "Mitchell", "Carter", "Roberts", "Turner", "Phillips", "Evans"
];

/// 中国省份
pub const CN_PROVINCES: &[&str] = &[
    "北京市", "天津市", "上海市", "重庆市",
    "河北省", "山西省", "辽宁省", "吉林省", "黑龙江省",
    "江苏省", "浙江省", "安徽省", "福建省", "江西省", "山东省",
    "河南省", "湖北省", "湖南省", "广东省", "海南省",
    "四川省", "贵州省", "云南省", "陕西省", "甘肃省", "青海省",
    "台湾省", "内蒙古自治区", "广西壮族自治区", "西藏自治区",
    "宁夏回族自治区", "新疆维吾尔自治区", "香港特别行政区", "澳门特别行政区"
];

/// 中国城市（主要城市）
pub const CN_CITIES: &[&str] = &[
    "北京", "上海", "广州", "深圳", "杭州", "南京", "苏州", "武汉", "成都", "重庆",
    "西安", "天津", "青岛", "大连", "宁波", "厦门", "福州", "长沙", "郑州", "济南",
    "沈阳", "哈尔滨", "长春", "石家庄", "太原", "合肥", "南昌", "昆明", "贵阳", "南宁",
    "海口", "兰州", "银川", "西宁", "乌鲁木齐", "呼和浩特", "拉萨", "珠海", "东莞", "佛山",
    "中山", "惠州", "无锡", "常州", "南通", "扬州", "镇江", "徐州", "温州", "绍兴",
    "嘉兴", "金华", "台州", "烟台", "潍坊", "临沂", "淄博", "唐山", "保定", "廊坊"
];

/// 中国城市区县
pub const CN_DISTRICTS: &[&str] = &[
    "朝阳区", "海淀区", "西城区", "东城区", "丰台区", "石景山区", "通州区", "顺义区",
    "浦东新区", "黄浦区", "徐汇区", "长宁区", "静安区", "普陀区", "虹口区", "杨浦区",
    "天河区", "越秀区", "海珠区", "荔湾区", "白云区", "黄埔区", "番禺区", "花都区",
    "福田区", "罗湖区", "南山区", "盐田区", "宝安区", "龙岗区", "龙华区", "坪山区",
    "西湖区", "上城区", "拱墅区", "滨江区", "萧山区", "余杭区", "临平区", "钱塘区",
    "玄武区", "秦淮区", "建邺区", "鼓楼区", "栖霞区", "雨花台区", "江宁区", "浦口区"
];

/// 街道名称
pub const CN_STREETS: &[&str] = &[
    "人民路", "建设路", "中山路", "解放路", "和平路", "光明路", "幸福路", "胜利路",
    "长安街", "南京路", "淮海路", "北京路", "上海路", "广州路", "深圳路", "杭州路",
    "科技大道", "创业大道", "滨江大道", "滨海大道", "东风大道", "金桥大道", "世纪大道",
    "新华街", "文化街", "商业街", "步行街", "金融街", "学府路", "大学路", "科研路"
];

/// 小区名称
pub const CN_COMMUNITIES: &[&str] = &[
    "阳光花园", "幸福小区", "和谐家园", "金色家园", "翠苑小区", "绿城花园",
    "碧桂园", "万科城", "恒大花园", "保利花园", "中海锦城", "华润悦府",
    "龙湖花园", "融创壹号院", "绿城百合", "世纪花园", "锦绣花园", "紫荆花园",
    "玫瑰园", "牡丹园", "桂花园", "梅花园", "兰花园", "菊花园", "竹园小区"
];

/// 血型
pub const BLOOD_TYPES: &[&str] = &["A型", "B型", "AB型", "O型"];

/// 星座
pub const ZODIAC_SIGNS: [&str; 12] = [
    "摩羯座", "水瓶座", "双鱼座", "白羊座", "金牛座", "双子座",
    "巨蟹座", "狮子座", "处女座", "天秤座", "天蝎座", "射手座"
];

/// 生肖
pub const CHINESE_ZODIAC: [&str; 12] = [
    "鼠", "牛", "虎", "兔", "龙", "蛇",
    "马", "羊", "猴", "鸡", "狗", "猪"
];

/// 邮箱域名
pub const EMAIL_DOMAINS: &[&str] = &[
    "qq.com", "163.com", "126.com", "gmail.com", "outlook.com",
    "hotmail.com", "yahoo.com", "sina.com", "sohu.com", "foxmail.com"
];
