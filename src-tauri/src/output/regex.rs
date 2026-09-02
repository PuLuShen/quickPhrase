use lazy_static::lazy_static;
use regex::Regex;

// 使用 lazy_static 定义静态正则表达式，避免每次调用时重新编译
lazy_static! {
    pub static ref DATE_RE: Regex = Regex::new(r"\{\{date:([^}]+)\}\}").unwrap();
    pub static ref ENV_RE: Regex = Regex::new(r"\{\{env:([^}]+)\}\}").unwrap();
    pub static ref RANDOM_RE: Regex = Regex::new(r"\{\{random:(\d+)-(\d+)\}\}").unwrap();
    pub static ref RANDOM_STR_RE: Regex = Regex::new(r"\{\{random_str:(\d+)\}\}").unwrap();
    pub static ref COUNTER_RE: Regex = Regex::new(r"\{\{counter:([^:]+)(?::(\d+))?(?::(\d+))?\}\}").unwrap();
    pub static ref SELECT_RE: Regex = Regex::new(r"\{\{select:([^}]+)\}\}").unwrap();
    pub static ref IF_RE: Regex = Regex::new(r"\{\{if:([^:}]+):([^:}]*):([^}]*)\}\}").unwrap();
    pub static ref REPEAT_RE: Regex = Regex::new(r"\{\{repeat:(\d+):([^}]+)\}\}").unwrap();
    // 计算器相关
    pub static ref CALC_RE: Regex = Regex::new(r"\{\{calc:([^}]+)\}\}").unwrap();
    // 数学计算增强 - 单参数（合并 sqrt/abs/round/floor/ceil/factorial/is_prime/is_even/is_odd/ln/exp/sin/cos/tan 为单一正则）
    pub static ref MATH_1OP_RE: Regex = Regex::new(r"\{\{(sqrt|abs|round|floor|ceil|factorial|is_prime|is_even|is_odd|ln|exp|sin|cos|tan):([^}]+)\}\}").unwrap();
    // 数学计算增强 - 双参数（合并 add/sub/mul/div/mod/pow/min/max/gcd/lcm/percent/log 为单一正则）
    pub static ref MATH_2OP_RE: Regex = Regex::new(r"\{\{(add|sub|mul|div|mod|pow|min|max|gcd|lcm|percent|log):([^:}]+):([^}]+)\}\}").unwrap();
    // 数学计算增强 - 多参数
    pub static ref SUM_RE: Regex = Regex::new(r"\{\{sum:([^}]+)\}\}").unwrap();
    pub static ref AVG_RE: Regex = Regex::new(r"\{\{avg:([^}]+)\}\}").unwrap();
    // 随机生成增强
    pub static ref RANDOM_HEX_RE: Regex = Regex::new(r"\{\{random_hex:(\d+)\}\}").unwrap();
    pub static ref RANDOM_INT_RE: Regex = Regex::new(r"\{\{random_int:(\d+)-(\d+)\}\}").unwrap();
    pub static ref RANDOM_FLOAT_RE: Regex = Regex::new(r"\{\{random_float:(\d*\.?\d*)-(\d*\.?\d*)(?::(\d+))?\}\}").unwrap();
    pub static ref RANDOM_BOOL_RE: Regex = Regex::new(r"\{\{random_bool\}\}").unwrap();
    pub static ref RANDOM_COLOR_RE: Regex = Regex::new(r"\{\{random_color\}\}").unwrap();
    pub static ref LOREM_RE: Regex = Regex::new(r"\{\{lorem:(\d+)\}\}").unwrap();
    // 编程开发相关
    pub static ref MD5_RE: Regex = Regex::new(r"\{\{md5:([^}]+)\}\}").unwrap();
    pub static ref SHA1_RE: Regex = Regex::new(r"\{\{sha1:([^}]+)\}\}").unwrap();
    pub static ref SHA256_RE: Regex = Regex::new(r"\{\{sha256:([^}]+)\}\}").unwrap();
    pub static ref SHA512_RE: Regex = Regex::new(r"\{\{sha512:([^}]+)\}\}").unwrap();
    pub static ref NANOID_RE: Regex = Regex::new(r"\{\{nanoid:(\d+)\}\}").unwrap();
    pub static ref JSON_PRETTY_RE: Regex = Regex::new(r"\{\{json_pretty:([^}]+)\}\}").unwrap();
    pub static ref JSON_MINIFY_RE: Regex = Regex::new(r"\{\{json_minify:([^}]+)\}\}").unwrap();
    pub static ref FORMAT_NUMBER_RE: Regex = Regex::new(r"\{\{format_number:([^:]+):([^}]+)\}\}").unwrap();
    pub static ref FORMAT_CURRENCY_RE: Regex = Regex::new(r"\{\{format_currency:([^:]+):([^}]+)\}\}").unwrap();
    pub static ref FORMAT_PERCENT_RE: Regex = Regex::new(r"\{\{format_percent:([^:]+):(\d+)\}\}").unwrap();
    pub static ref FORMAT_FILESIZE_RE: Regex = Regex::new(r"\{\{format_filesize:([^}]+)\}\}").unwrap();
    pub static ref FORMAT_DURATION_RE: Regex = Regex::new(r"\{\{format_duration:([^}]+)\}\}").unwrap();
    // 颜色相关变量
    pub static ref COLOR_RGB_RE: Regex = Regex::new(r"\{\{color_rgb\}\}").unwrap();
    pub static ref COLOR_HSL_RE: Regex = Regex::new(r"\{\{color_hsl\}\}").unwrap();
    pub static ref COLOR_NAME_RE: Regex = Regex::new(r"\{\{color_name\}\}").unwrap();
    pub static ref HEX_TO_RGB_RE: Regex = Regex::new(r"\{\{hex_to_rgb:([^}]+)\}\}").unwrap();
    pub static ref RGB_TO_HEX_RE: Regex = Regex::new(r"\{\{rgb_to_hex:(\d+):(\d+):(\d+)\}\}").unwrap();
    pub static ref COLOR_PALETTE_RE: Regex = Regex::new(r"\{\{color_palette:(\d+)\}\}").unwrap();
    pub static ref COLOR_LIGHTEN_RE: Regex = Regex::new(r"\{\{color_lighten:([^:]+):([^}]+)\}\}").unwrap();
    pub static ref COLOR_DARKEN_RE: Regex = Regex::new(r"\{\{color_darken:([^:]+):([^}]+)\}\}").unwrap();
    // 日期时间增强
    pub static ref DATE_ADD_RE: Regex = Regex::new(r"\{\{date_add:([^:}]+):([^}]+)\}\}").unwrap();
    pub static ref DATE_SUB_RE: Regex = Regex::new(r"\{\{date_sub:([^:}]+):([^}]+)\}\}").unwrap();
    pub static ref DATE_DIFF_RE: Regex = Regex::new(r"\{\{date_diff:([^:}]+):([^}]+)\}\}").unwrap();
    pub static ref DATE_FORMAT_RE: Regex = Regex::new(r"\{\{date_format:([^:}]+):([^}]+)\}\}").unwrap();
    pub static ref DATE_IS_WEEKEND_RE: Regex = Regex::new(r"\{\{date_is_weekend:([^}]+)\}\}").unwrap();
    pub static ref DATE_COUNTDOWN_RE: Regex = Regex::new(r"\{\{date_countdown:([^}]+)\}\}").unwrap();
    pub static ref DURATION_RE: Regex = Regex::new(r"\{\{duration:([^}]+)\}\}").unwrap();
    // 人物信息相关
    pub static ref AGE_RE: Regex = Regex::new(r"\{\{age:(\d+):(\d+)\}\}").unwrap();
    pub static ref PASSWORD_RE: Regex = Regex::new(r"\{\{password:(\d+)\}\}").unwrap();
    pub static ref ADDRESS_CN_RE: Regex = Regex::new(r"\{\{address_cn\}\}").unwrap();
    pub static ref CITY_CN_RE: Regex = Regex::new(r"\{\{city_cn\}\}").unwrap();
    pub static ref PROVINCE_CN_RE: Regex = Regex::new(r"\{\{province_cn\}\}").unwrap();
    // 文本处理相关
    pub static ref UPPER_RE: Regex = Regex::new(r"\{\{upper:([^}]+)\}\}").unwrap();
    pub static ref LOWER_RE: Regex = Regex::new(r"\{\{lower:([^}]+)\}\}").unwrap();
    pub static ref CAPITALIZE_RE: Regex = Regex::new(r"\{\{capitalize:([^}]+)\}\}").unwrap();
    pub static ref TITLE_RE: Regex = Regex::new(r"\{\{title:([^}]+)\}\}").unwrap();
    pub static ref REVERSE_RE: Regex = Regex::new(r"\{\{reverse:([^}]+)\}\}").unwrap();
    pub static ref TRIM_RE: Regex = Regex::new(r"\{\{trim:([^}]+)\}\}").unwrap();
    pub static ref STRIP_RE: Regex = Regex::new(r"\{\{strip:([^}]+)\}\}").unwrap();
    pub static ref LENGTH_RE: Regex = Regex::new(r"\{\{length:([^}]+)\}\}").unwrap();
    pub static ref WORD_COUNT_RE: Regex = Regex::new(r"\{\{word_count:([^}]+)\}\}").unwrap();
    pub static ref CHAR_COUNT_RE: Regex = Regex::new(r"\{\{char_count:([^}]+)\}\}").unwrap();
    pub static ref SUBSTRING_RE: Regex = Regex::new(r"\{\{substring:([^:]+):(\d+):(\d+)\}\}").unwrap();
    pub static ref REPLACE_RE: Regex = Regex::new(r"\{\{replace:([^:]+):([^:]*):([^}]*)\}\}").unwrap();
    pub static ref PAD_LEFT_RE: Regex = Regex::new(r"\{\{pad_left:([^:]+):(\d+):([^}]*)\}\}").unwrap();
    pub static ref PAD_RIGHT_RE: Regex = Regex::new(r"\{\{pad_right:([^:]+):(\d+):([^}]*)\}\}").unwrap();
    pub static ref TRUNCATE_RE: Regex = Regex::new(r"\{\{truncate:([^:]+):(\d+):([^}]*)\}\}").unwrap();
    pub static ref INITIALS_RE: Regex = Regex::new(r"\{\{initials:([^}]+)\}\}").unwrap();
    pub static ref SLUG_RE: Regex = Regex::new(r"\{\{slug:([^}]+)\}\}").unwrap();
    pub static ref CAMEL_CASE_RE: Regex = Regex::new(r"\{\{camel_case:([^}]+)\}\}").unwrap();
    pub static ref SNAKE_CASE_RE: Regex = Regex::new(r"\{\{snake_case:([^}]+)\}\}").unwrap();
    pub static ref KEBAB_CASE_RE: Regex = Regex::new(r"\{\{kebab_case:([^}]+)\}\}").unwrap();
    pub static ref PASCAL_CASE_RE: Regex = Regex::new(r"\{\{pascal_case:([^}]+)\}\}").unwrap();
    pub static ref ESCAPE_HTML_RE: Regex = Regex::new(r"\{\{escape_html:([^}]+)\}\}").unwrap();
    pub static ref UNESCAPE_HTML_RE: Regex = Regex::new(r"\{\{unescape_html:([^}]+)\}\}").unwrap();
    pub static ref ESCAPE_JSON_RE: Regex = Regex::new(r"\{\{escape_json:([^}]+)\}\}").unwrap();
    // 编码转换相关
    pub static ref BASE64_ENCODE_RE: Regex = Regex::new(r"\{\{base64_encode:([^}]+)\}\}").unwrap();
    pub static ref BASE64_DECODE_RE: Regex = Regex::new(r"\{\{base64_decode:([^}]+)\}\}").unwrap();
    pub static ref URL_ENCODE_RE: Regex = Regex::new(r"\{\{url_encode:([^}]+)\}\}").unwrap();
    pub static ref URL_DECODE_RE: Regex = Regex::new(r"\{\{url_decode:([^}]+)\}\}").unwrap();
    pub static ref HTML_ENCODE_RE: Regex = Regex::new(r"\{\{html_encode:([^}]+)\}\}").unwrap();
    pub static ref HTML_DECODE_RE: Regex = Regex::new(r"\{\{html_decode:([^}]+)\}\}").unwrap();
    pub static ref UNICODE_ENCODE_RE: Regex = Regex::new(r"\{\{unicode_encode:([^}]+)\}\}").unwrap();
    pub static ref UNICODE_DECODE_RE: Regex = Regex::new(r"\{\{unicode_decode:([^}]+)\}\}").unwrap();
    pub static ref HEX_ENCODE_RE: Regex = Regex::new(r"\{\{hex_encode:([^}]+)\}\}").unwrap();
    pub static ref HEX_DECODE_RE: Regex = Regex::new(r"\{\{hex_decode:([^}]+)\}\}").unwrap();
    pub static ref CHAR_CODE_RE: Regex = Regex::new(r"\{\{char_code:([^}]+)\}\}").unwrap();
    pub static ref CHAR_FROM_CODE_RE: Regex = Regex::new(r"\{\{char_from_code:([^}]+)\}\}").unwrap();
}
