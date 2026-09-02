<template>
  <div class="dynamic-variable-panel">
    <!-- 使用提示区域 -->
    <div class="usage-tip">
      <Info :size="16" class="tip-icon" />
      <span class="tip-text">{{ t('dynamicVariable.usageTip') }}</span>
    </div>

    <!-- 搜索框 -->
    <Input
      v-model="searchQuery"
      :placeholder="t('dynamicVariable.searchPlaceholder')"
      class="search-input"
    />

    <!-- 左右分栏布局 -->
    <div class="split-layout">
      <!-- 左侧分类列表 -->
      <div class="category-sidebar" role="tablist">
        <div
          v-for="cat in categories"
          :key="cat.value"
          class="category-item"
          :class="{ active: selectedCategory === cat.value }"
          role="tab"
          :aria-selected="selectedCategory === cat.value"
          :aria-label="cat.label"
          tabindex="0"
          @click="selectedCategory = cat.value"
          @keydown.enter.prevent="selectedCategory = cat.value"
          @keydown.space.prevent="selectedCategory = cat.value"
        >
          <span class="category-label">{{ cat.label }}</span>
          <span class="category-count">{{ getCategoryCount(cat.value) }}</span>
        </div>
      </div>

      <!-- 右侧变量列表 -->
      <div class="variable-panel">
        <div v-if="categoryVariables.length > 0" class="variables-container">
          <!-- 时间日期分类 -->
          <template v-if="selectedCategory === 'all'">
            <div v-if="timeVariables.length > 0" class="variable-category">
              <div class="category-title">{{ t('dynamicVariable.category.time') }}</div>
              <div class="variable-list">
                <div
                  v-for="dv in timeVariables"
                  :key="dv.value"
                  class="variable-item"
                  role="button"
                  tabindex="0"
                  :aria-label="dv.value"
                  @click="handleSelect(dv.value)"
                  @keydown.enter.prevent="handleSelect(dv.value)"
                  @keydown.space.prevent="handleSelect(dv.value)"
                >
                  <div class="item-row-1">
                    <div class="variable-name">{{ dv.value }}</div>
                    <div class="variable-desc-short">{{ dv.description }}</div>
                  </div>
                  <div class="item-row-2">{{ dv.usage }}</div>
                </div>
              </div>
            </div>

            <div v-if="randomVariables.length > 0" class="variable-category">
              <div class="category-title">{{ t('dynamicVariable.category.random') }}</div>
              <div class="variable-list">
                <div
                  v-for="dv in randomVariables"
                  :key="dv.value"
                  class="variable-item"
                  role="button"
                  tabindex="0"
                  :aria-label="dv.value"
                  @click="handleSelect(dv.value)"
                  @keydown.enter.prevent="handleSelect(dv.value)"
                  @keydown.space.prevent="handleSelect(dv.value)"
                >
                  <div class="item-row-1">
                    <div class="variable-name">{{ dv.value }}</div>
                    <div class="variable-desc-short">{{ dv.description }}</div>
                  </div>
                  <div class="item-row-2">{{ dv.usage }}</div>
                </div>
              </div>
            </div>

            <div v-if="inputVariables.length > 0" class="variable-category">
              <div class="category-title">{{ t('dynamicVariable.category.input') }}</div>
              <div class="variable-list">
                <div
                  v-for="dv in inputVariables"
                  :key="dv.value"
                  class="variable-item"
                  role="button"
                  tabindex="0"
                  :aria-label="dv.value"
                  @click="handleSelect(dv.value)"
                  @keydown.enter.prevent="handleSelect(dv.value)"
                  @keydown.space.prevent="handleSelect(dv.value)"
                >
                  <div class="item-row-1">
                    <div class="variable-name">{{ dv.value }}</div>
                    <div class="variable-desc-short">{{ dv.description }}</div>
                  </div>
                  <div class="item-row-2">{{ dv.usage }}</div>
                </div>
              </div>
            </div>

            <div v-if="systemVariables.length > 0" class="variable-category">
              <div class="category-title">{{ t('dynamicVariable.category.system') }}</div>
              <div class="variable-list">
                <div
                  v-for="dv in systemVariables"
                  :key="dv.value"
                  class="variable-item"
                  role="button"
                  tabindex="0"
                  :aria-label="dv.value"
                  @click="handleSelect(dv.value)"
                  @keydown.enter.prevent="handleSelect(dv.value)"
                  @keydown.space.prevent="handleSelect(dv.value)"
                >
                  <div class="item-row-1">
                    <div class="variable-name">{{ dv.value }}</div>
                    <div class="variable-desc-short">{{ dv.description }}</div>
                  </div>
                  <div class="item-row-2">{{ dv.usage }}</div>
                </div>
              </div>
            </div>

            <div v-if="networkVariables.length > 0" class="variable-category">
              <div class="category-title">{{ t('dynamicVariable.category.network') }}</div>
              <div class="variable-list">
                <div
                  v-for="dv in networkVariables"
                  :key="dv.value"
                  class="variable-item"
                  role="button"
                  tabindex="0"
                  :aria-label="dv.value"
                  @click="handleSelect(dv.value)"
                  @keydown.enter.prevent="handleSelect(dv.value)"
                  @keydown.space.prevent="handleSelect(dv.value)"
                >
                  <div class="item-row-1">
                    <div class="variable-name">{{ dv.value }}</div>
                    <div class="variable-desc-short">{{ dv.description }}</div>
                  </div>
                  <div class="item-row-2">{{ dv.usage }}</div>
                </div>
              </div>
            </div>

            <div v-if="calculatorVariables.length > 0" class="variable-category">
              <div class="category-title">{{ t('dynamicVariable.category.calculator') }}</div>
              <div class="variable-list">
                <div
                  v-for="dv in calculatorVariables"
                  :key="dv.value"
                  class="variable-item"
                  role="button"
                  tabindex="0"
                  :aria-label="dv.value"
                  @click="handleSelect(dv.value)"
                  @keydown.enter.prevent="handleSelect(dv.value)"
                  @keydown.space.prevent="handleSelect(dv.value)"
                >
                  <div class="item-row-1">
                    <div class="variable-name">{{ dv.value }}</div>
                    <div class="variable-desc-short">{{ dv.description }}</div>
                  </div>
                  <div class="item-row-2">{{ dv.usage }}</div>
                </div>
              </div>
            </div>

            <div v-if="encodingVariables.length > 0" class="variable-category">
              <div class="category-title">{{ t('dynamicVariable.category.encoding') }}</div>
              <div class="variable-list">
                <div
                  v-for="dv in encodingVariables"
                  :key="dv.value"
                  class="variable-item"
                  role="button"
                  tabindex="0"
                  :aria-label="dv.value"
                  @click="handleSelect(dv.value)"
                  @keydown.enter.prevent="handleSelect(dv.value)"
                  @keydown.space.prevent="handleSelect(dv.value)"
                >
                  <div class="item-row-1">
                    <div class="variable-name">{{ dv.value }}</div>
                    <div class="variable-desc-short">{{ dv.description }}</div>
                  </div>
                  <div class="item-row-2">{{ dv.usage }}</div>
                </div>
              </div>
            </div>

            <div v-if="devVariables.length > 0" class="variable-category">
              <div class="category-title">{{ t('dynamicVariable.category.dev') }}</div>
              <div class="variable-list">
                <div
                  v-for="dv in devVariables"
                  :key="dv.value"
                  class="variable-item"
                  role="button"
                  tabindex="0"
                  :aria-label="dv.value"
                  @click="handleSelect(dv.value)"
                  @keydown.enter.prevent="handleSelect(dv.value)"
                  @keydown.space.prevent="handleSelect(dv.value)"
                >
                  <div class="item-row-1">
                    <div class="variable-name">{{ dv.value }}</div>
                    <div class="variable-desc-short">{{ dv.description }}</div>
                  </div>
                  <div class="item-row-2">{{ dv.usage }}</div>
                </div>
              </div>
            </div>

            <div v-if="personVariables.length > 0" class="variable-category">
              <div class="category-title">{{ t('dynamicVariable.category.person') }}</div>
              <div class="variable-list">
                <div
                  v-for="dv in personVariables"
                  :key="dv.value"
                  class="variable-item"
                  role="button"
                  tabindex="0"
                  :aria-label="dv.value"
                  @click="handleSelect(dv.value)"
                  @keydown.enter.prevent="handleSelect(dv.value)"
                  @keydown.space.prevent="handleSelect(dv.value)"
                >
                  <div class="item-row-1">
                    <div class="variable-name">{{ dv.value }}</div>
                    <div class="variable-desc-short">{{ dv.description }}</div>
                  </div>
                  <div class="item-row-2">{{ dv.usage }}</div>
                </div>
              </div>
            </div>

            <div v-if="textVariables.length > 0" class="variable-category">
              <div class="category-title">{{ t('dynamicVariable.category.text') }}</div>
              <div class="variable-list">
                <div
                  v-for="dv in textVariables"
                  :key="dv.value"
                  class="variable-item"
                  role="button"
                  tabindex="0"
                  :aria-label="dv.value"
                  @click="handleSelect(dv.value)"
                  @keydown.enter.prevent="handleSelect(dv.value)"
                  @keydown.space.prevent="handleSelect(dv.value)"
                >
                  <div class="item-row-1">
                    <div class="variable-name">{{ dv.value }}</div>
                    <div class="variable-desc-short">{{ dv.description }}</div>
                  </div>
                  <div class="item-row-2">{{ dv.usage }}</div>
                </div>
              </div>
            </div>

            <div v-if="colorVariables.length > 0" class="variable-category">
              <div class="category-title">{{ t('dynamicVariable.category.color') }}</div>
              <div class="variable-list">
                <div
                  v-for="dv in colorVariables"
                  :key="dv.value"
                  class="variable-item"
                  role="button"
                  tabindex="0"
                  :aria-label="dv.value"
                  @click="handleSelect(dv.value)"
                  @keydown.enter.prevent="handleSelect(dv.value)"
                  @keydown.space.prevent="handleSelect(dv.value)"
                >
                  <div class="item-row-1">
                    <div class="variable-name">{{ dv.value }}</div>
                    <div class="variable-desc-short">{{ dv.description }}</div>
                  </div>
                  <div class="item-row-2">{{ dv.usage }}</div>
                </div>
              </div>
            </div>
          </template>

          <!-- 单个分类显示 -->
          <template v-else>
            <div class="variable-list">
              <div
                v-for="dv in categoryVariables"
                :key="dv.value"
                class="variable-item"
                role="button"
                tabindex="0"
                :aria-label="dv.value"
                @click="handleSelect(dv.value)"
                @keydown.enter.prevent="handleSelect(dv.value)"
                @keydown.space.prevent="handleSelect(dv.value)"
              >
                <div class="item-row-1">
                  <div class="variable-name">{{ dv.value }}</div>
                  <div class="variable-desc-short">{{ dv.description }}</div>
                </div>
                <div class="item-row-2">{{ dv.usage }}</div>
              </div>
            </div>
          </template>
        </div>

        <div v-else class="empty-state">
          <Empty :description="t('dynamicVariable.noResults')" />
        </div>
      </div>
    </div>
  </div>
</template>

<script setup>
import { ref, computed } from 'vue'
import { Info } from 'lucide-vue-next'
import { Input } from '@/components/ui/input'
import { Empty } from '@/components/ui/empty'
import { useI18n } from '../i18n'

const emit = defineEmits(['select'])

const { t } = useI18n()

const searchQuery = ref('')
const selectedCategory = ref('all')

const categories = computed(() => [
  { value: 'all', label: t('dynamicVariable.category.all') },
  { value: 'time', label: t('dynamicVariable.category.time') },
  { value: 'random', label: t('dynamicVariable.category.random') },
  { value: 'color', label: t('dynamicVariable.category.color') },
  { value: 'input', label: t('dynamicVariable.category.input') },
  { value: 'system', label: t('dynamicVariable.category.system') },
  { value: 'network', label: t('dynamicVariable.category.network') },
  { value: 'calculator', label: t('dynamicVariable.category.calculator') },
  { value: 'encoding', label: t('dynamicVariable.category.encoding') },
  { value: 'dev', label: t('dynamicVariable.category.dev') },
  { value: 'person', label: t('dynamicVariable.category.person') },
  { value: 'text', label: t('dynamicVariable.category.text') }
])

const allVariables = computed(() => [
  // ========== 时间日期分类 ==========
  { 
    value: '{{date}}', 
    description: t('dynamicVariable.dateDesc'), 
    example: '2024-01-15', 
    usage: t('dynamicVariable.dateUsage'),
    category: 'time' 
  },
  { 
    value: '{{time}}', 
    description: t('dynamicVariable.timeDesc'), 
    example: '14:30:25', 
    usage: t('dynamicVariable.timeUsage'),
    category: 'time' 
  },
  { 
    value: '{{datetime}}', 
    description: t('dynamicVariable.datetimeDesc'), 
    example: '2024-01-15 14:30:25', 
    usage: t('dynamicVariable.datetimeUsage'),
    category: 'time' 
  },
  { 
    value: '{{year}}', 
    description: t('dynamicVariable.yearDesc'), 
    example: '2024', 
    usage: t('dynamicVariable.yearUsage'),
    category: 'time' 
  },
  { 
    value: '{{month}}', 
    description: t('dynamicVariable.monthDesc'), 
    example: '01', 
    usage: t('dynamicVariable.monthUsage'),
    category: 'time' 
  },
  { 
    value: '{{day}}', 
    description: t('dynamicVariable.dayDesc'), 
    example: '15', 
    usage: t('dynamicVariable.dayUsage'),
    category: 'time' 
  },
  { 
    value: '{{hour}}', 
    description: t('dynamicVariable.hourDesc'), 
    example: '14', 
    usage: t('dynamicVariable.hourUsage'),
    category: 'time' 
  },
  { 
    value: '{{minute}}', 
    description: t('dynamicVariable.minuteDesc'), 
    example: '30', 
    usage: t('dynamicVariable.minuteUsage'),
    category: 'time' 
  },
  { 
    value: '{{second}}', 
    description: t('dynamicVariable.secondDesc'), 
    example: '25', 
    usage: t('dynamicVariable.secondUsage'),
    category: 'time' 
  },
  { 
    value: '{{weekday}}', 
    description: t('dynamicVariable.weekdayDesc'), 
    example: t('dynamicVariable.weekdayExample'), 
    usage: t('dynamicVariable.weekdayUsage'),
    category: 'time' 
  },
  { 
    value: '{{weekday_short}}', 
    description: t('dynamicVariable.weekdayShortDesc'), 
    example: '一', 
    usage: t('dynamicVariable.weekdayShortUsage'),
    category: 'time' 
  },
  { 
    value: '{{date:%Y年%m月%d日}}', 
    description: t('dynamicVariable.dateFormatDesc'), 
    example: '2024年01月15日', 
    usage: t('dynamicVariable.dateFormatUsage'),
    category: 'time' 
  },
  // 时间日期增强
  { 
    value: '{{timestamp}}', 
    description: t('dynamicVariable.timestampDesc'), 
    example: '1705312225', 
    usage: t('dynamicVariable.timestampUsage'),
    category: 'time' 
  },
  { 
    value: '{{timestamp_ms}}', 
    description: t('dynamicVariable.timestampMsDesc'), 
    example: '1705312225123', 
    usage: t('dynamicVariable.timestampMsUsage'),
    category: 'time' 
  },
  { 
    value: '{{week_of_year}}', 
    description: t('dynamicVariable.weekOfYearDesc'), 
    example: '3', 
    usage: t('dynamicVariable.weekOfYearUsage'),
    category: 'time' 
  },
  { 
    value: '{{quarter}}', 
    description: t('dynamicVariable.quarterDesc'), 
    example: '1', 
    usage: t('dynamicVariable.quarterUsage'),
    category: 'time' 
  },
  { 
    value: '{{is_leap_year}}', 
    description: t('dynamicVariable.isLeapYearDesc'), 
    example: 'true', 
    usage: t('dynamicVariable.isLeapYearUsage'),
    category: 'time' 
  },
  { 
    value: '{{days_in_month}}', 
    description: t('dynamicVariable.daysInMonthDesc'), 
    example: '31', 
    usage: t('dynamicVariable.daysInMonthUsage'),
    category: 'time' 
  },

  // ========== 随机生成分类 ==========
  { 
    value: '{{random:1-100}}', 
    description: t('dynamicVariable.randomDesc'), 
    example: '42', 
    usage: t('dynamicVariable.randomUsage'),
    category: 'random' 
  },
  { 
    value: '{{random_str:8}}', 
    description: t('dynamicVariable.randomStrDesc'), 
    example: 'aB3xK9mP', 
    usage: t('dynamicVariable.randomStrUsage'),
    category: 'random' 
  },
  { 
    value: '{{uuid}}', 
    description: t('dynamicVariable.uuidDesc'), 
    example: '550e8400-...', 
    usage: t('dynamicVariable.uuidUsage'),
    category: 'random' 
  },
  { 
    value: '{{select:选项1|选项2|选项3}}', 
    description: t('dynamicVariable.selectDesc'), 
    example: '选项2', 
    usage: t('dynamicVariable.selectUsage'),
    category: 'random' 
  },
  { 
    value: '{{counter:计数器名}}', 
    description: t('dynamicVariable.counterDesc'), 
    example: '1', 
    usage: t('dynamicVariable.counterUsage'),
    category: 'random' 
  },
  { 
    value: '{{counter:计数器名:0:1}}', 
    description: t('dynamicVariable.counterFullDesc'), 
    example: '1', 
    usage: t('dynamicVariable.counterFullUsage'),
    category: 'random' 
  },
  { 
    value: '{{repeat:3:内容}}', 
    description: t('dynamicVariable.repeatDesc'), 
    example: '内容内容内容', 
    usage: t('dynamicVariable.repeatUsage'),
    category: 'random' 
  },
  // 随机生成增强
  { 
    value: '{{random_hex:8}}', 
    description: t('dynamicVariable.randomHexDesc'), 
    example: 'a3f2c8d1', 
    usage: t('dynamicVariable.randomHexUsage'),
    category: 'random' 
  },
  { 
    value: '{{random_int:1-100}}', 
    description: t('dynamicVariable.randomIntDesc'), 
    example: '42', 
    usage: t('dynamicVariable.randomIntUsage'),
    category: 'random' 
  },
  { 
    value: '{{random_float:0-1:2}}', 
    description: t('dynamicVariable.randomFloatDesc'), 
    example: '0.73', 
    usage: t('dynamicVariable.randomFloatUsage'),
    category: 'random' 
  },
  { 
    value: '{{random_bool}}', 
    description: t('dynamicVariable.randomBoolDesc'), 
    example: 'true', 
    usage: t('dynamicVariable.randomBoolUsage'),
    category: 'random' 
  },
  { 
    value: '{{random_color}}', 
    description: t('dynamicVariable.randomColorDesc'), 
    example: '#a3f2c8', 
    usage: t('dynamicVariable.randomColorUsage'),
    category: 'random' 
  },
  { 
    value: '{{lorem:10}}', 
    description: t('dynamicVariable.loremDesc'), 
    example: 'lorem ipsum dolor...', 
    usage: t('dynamicVariable.loremUsage'),
    category: 'random' 
  },

  // ========== 输入获取分类 ==========
  { 
    value: '{{clipboard}}', 
    description: t('dynamicVariable.clipboardDesc'), 
    example: t('dynamicVariable.clipboardExample'), 
    usage: t('dynamicVariable.clipboardUsage'),
    category: 'input' 
  },
  { 
    value: '{{env:USERNAME}}', 
    description: t('dynamicVariable.envDesc'), 
    example: '张三', 
    usage: t('dynamicVariable.envUsage'),
    category: 'input' 
  },
  { 
    value: '{{env:HOME}}', 
    description: t('dynamicVariable.envHomeDesc'), 
    example: '/home/user', 
    usage: t('dynamicVariable.envHomeUsage'),
    category: 'input' 
  },
  { 
    value: '{{newline}}', 
    description: t('dynamicVariable.newlineDesc'), 
    example: '\\n', 
    usage: t('dynamicVariable.newlineUsage'),
    category: 'input' 
  },
  { 
    value: '{{tab}}', 
    description: t('dynamicVariable.tabDesc'), 
    example: '\\t', 
    usage: t('dynamicVariable.tabUsage'),
    category: 'input' 
  },
  { 
    value: '{{if:条件:真值:假值}}', 
    description: t('dynamicVariable.ifDesc'), 
    example: '真值', 
    usage: t('dynamicVariable.ifUsage'),
    category: 'input' 
  },

  // ========== 系统信息分类 ==========
  { 
    value: '{{os_type}}', 
    description: t('dynamicVariable.osTypeDesc'), 
    example: 'Windows', 
    usage: t('dynamicVariable.osTypeUsage'),
    category: 'system' 
  },
  { 
    value: '{{os_version}}', 
    description: t('dynamicVariable.osVersionDesc'), 
    example: 'Windows 11', 
    usage: t('dynamicVariable.osVersionUsage'),
    category: 'system' 
  },
  { 
    value: '{{hostname}}', 
    description: t('dynamicVariable.hostnameDesc'), 
    example: 'DESKTOP-ABC', 
    usage: t('dynamicVariable.hostnameUsage'),
    category: 'system' 
  },
  { 
    value: '{{username}}', 
    description: t('dynamicVariable.usernameDesc'), 
    example: '张三', 
    usage: t('dynamicVariable.usernameUsage'),
    category: 'system' 
  },
  { 
    value: '{{home_dir}}', 
    description: t('dynamicVariable.homeDirDesc'), 
    example: 'C:\\Users\\张三', 
    usage: t('dynamicVariable.homeDirUsage'),
    category: 'system' 
  },
  { 
    value: '{{temp_dir}}', 
    description: t('dynamicVariable.tempDirDesc'), 
    example: 'C:\\Users\\张三\\AppData\\Local\\Temp', 
    usage: t('dynamicVariable.tempDirUsage'),
    category: 'system' 
  },
  { 
    value: '{{current_dir}}', 
    description: t('dynamicVariable.currentDirDesc'), 
    example: 'D:\\Projects', 
    usage: t('dynamicVariable.currentDirUsage'),
    category: 'system' 
  },
  { 
    value: '{{cpu_count}}', 
    description: t('dynamicVariable.cpuCountDesc'), 
    example: '8', 
    usage: t('dynamicVariable.cpuCountUsage'),
    category: 'system' 
  },
  { 
    value: '{{memory_total}}', 
    description: t('dynamicVariable.memoryTotalDesc'), 
    example: '16.00', 
    usage: t('dynamicVariable.memoryTotalUsage'),
    category: 'system' 
  },

  // ========== 网络相关分类 ==========
  { 
    value: '{{local_ip}}', 
    description: t('dynamicVariable.localIpDesc'), 
    example: '192.168.1.100', 
    usage: t('dynamicVariable.localIpUsage'),
    category: 'network' 
  },
  { 
    value: '{{mac_address}}', 
    description: t('dynamicVariable.macAddressDesc'), 
    example: '00:1A:2B:3C:4D:5E', 
    usage: t('dynamicVariable.macAddressUsage'),
    category: 'network' 
  },

  // ========== 计算器分类 ==========
  { 
    value: '{{calc:1+2*3}}', 
    description: t('dynamicVariable.calcDesc'), 
    example: '7', 
    usage: t('dynamicVariable.calcUsage'),
    category: 'calculator' 
  },
  { 
    value: '{{sqrt:16}}', 
    description: t('dynamicVariable.sqrtDesc'), 
    example: '4', 
    usage: t('dynamicVariable.sqrtUsage'),
    category: 'calculator' 
  },
  { 
    value: '{{abs:-5}}', 
    description: t('dynamicVariable.absDesc'), 
    example: '5', 
    usage: t('dynamicVariable.absUsage'),
    category: 'calculator' 
  },
  { 
    value: '{{round:3.7}}', 
    description: t('dynamicVariable.roundDesc'), 
    example: '4', 
    usage: t('dynamicVariable.roundUsage'),
    category: 'calculator' 
  },
  { 
    value: '{{floor:3.7}}', 
    description: t('dynamicVariable.floorDesc'), 
    example: '3', 
    usage: t('dynamicVariable.floorUsage'),
    category: 'calculator' 
  },
  { 
    value: '{{ceil:3.2}}', 
    description: t('dynamicVariable.ceilDesc'), 
    example: '4', 
    usage: t('dynamicVariable.ceilUsage'),
    category: 'calculator' 
  },
  // 数学计算增强 - 双参数
  { 
    value: '{{add:5:3}}', 
    description: t('dynamicVariable.addDesc'), 
    example: '8', 
    usage: t('dynamicVariable.addUsage'),
    category: 'calculator' 
  },
  { 
    value: '{{sub:10:3}}', 
    description: t('dynamicVariable.subDesc'), 
    example: '7', 
    usage: t('dynamicVariable.subUsage'),
    category: 'calculator' 
  },
  { 
    value: '{{mul:4:5}}', 
    description: t('dynamicVariable.mulDesc'), 
    example: '20', 
    usage: t('dynamicVariable.mulUsage'),
    category: 'calculator' 
  },
  { 
    value: '{{div:20:4}}', 
    description: t('dynamicVariable.divDesc'), 
    example: '5', 
    usage: t('dynamicVariable.divUsage'),
    category: 'calculator' 
  },
  { 
    value: '{{mod:10:3}}', 
    description: t('dynamicVariable.modDesc'), 
    example: '1', 
    usage: t('dynamicVariable.modUsage'),
    category: 'calculator' 
  },
  { 
    value: '{{pow:2:3}}', 
    description: t('dynamicVariable.powDesc'), 
    example: '8', 
    usage: t('dynamicVariable.powUsage'),
    category: 'calculator' 
  },
  { 
    value: '{{min:5:3}}', 
    description: t('dynamicVariable.minDesc'), 
    example: '3', 
    usage: t('dynamicVariable.minUsage'),
    category: 'calculator' 
  },
  { 
    value: '{{max:5:3}}', 
    description: t('dynamicVariable.maxDesc'), 
    example: '5', 
    usage: t('dynamicVariable.maxUsage'),
    category: 'calculator' 
  },
  { 
    value: '{{gcd:12:8}}', 
    description: t('dynamicVariable.gcdDesc'), 
    example: '4', 
    usage: t('dynamicVariable.gcdUsage'),
    category: 'calculator' 
  },
  { 
    value: '{{lcm:4:6}}', 
    description: t('dynamicVariable.lcmDesc'), 
    example: '12', 
    usage: t('dynamicVariable.lcmUsage'),
    category: 'calculator' 
  },
  { 
    value: '{{percent:25:100}}', 
    description: t('dynamicVariable.percentDesc'), 
    example: '25.00%', 
    usage: t('dynamicVariable.percentUsage'),
    category: 'calculator' 
  },
  { 
    value: '{{log:100:10}}', 
    description: t('dynamicVariable.logDesc'), 
    example: '2', 
    usage: t('dynamicVariable.logUsage'),
    category: 'calculator' 
  },
  // 数学计算增强 - 单参数
  { 
    value: '{{factorial:5}}', 
    description: t('dynamicVariable.factorialDesc'), 
    example: '120', 
    usage: t('dynamicVariable.factorialUsage'),
    category: 'calculator' 
  },
  { 
    value: '{{is_prime:7}}', 
    description: t('dynamicVariable.isPrimeDesc'), 
    example: 'true', 
    usage: t('dynamicVariable.isPrimeUsage'),
    category: 'calculator' 
  },
  { 
    value: '{{is_even:4}}', 
    description: t('dynamicVariable.isEvenDesc'), 
    example: 'true', 
    usage: t('dynamicVariable.isEvenUsage'),
    category: 'calculator' 
  },
  { 
    value: '{{is_odd:5}}', 
    description: t('dynamicVariable.isOddDesc'), 
    example: 'true', 
    usage: t('dynamicVariable.isOddUsage'),
    category: 'calculator' 
  },
  { 
    value: '{{ln:2.718}}', 
    description: t('dynamicVariable.lnDesc'), 
    example: '1', 
    usage: t('dynamicVariable.lnUsage'),
    category: 'calculator' 
  },
  { 
    value: '{{exp:1}}', 
    description: t('dynamicVariable.expDesc'), 
    example: '2.718', 
    usage: t('dynamicVariable.expUsage'),
    category: 'calculator' 
  },
  { 
    value: '{{sin:1.57}}', 
    description: t('dynamicVariable.sinDesc'), 
    example: '1', 
    usage: t('dynamicVariable.sinUsage'),
    category: 'calculator' 
  },
  { 
    value: '{{cos:0}}', 
    description: t('dynamicVariable.cosDesc'), 
    example: '1', 
    usage: t('dynamicVariable.cosUsage'),
    category: 'calculator' 
  },
  { 
    value: '{{tan:0.785}}', 
    description: t('dynamicVariable.tanDesc'), 
    example: '1', 
    usage: t('dynamicVariable.tanUsage'),
    category: 'calculator' 
  },
  // 数学计算增强 - 多参数
  { 
    value: '{{sum:1:2:3:4:5}}', 
    description: t('dynamicVariable.sumDesc'), 
    example: '15', 
    usage: t('dynamicVariable.sumUsage'),
    category: 'calculator' 
  },
  { 
    value: '{{avg:10:20:30}}', 
    description: t('dynamicVariable.avgDesc'), 
    example: '20', 
    usage: t('dynamicVariable.avgUsage'),
    category: 'calculator' 
  },

  // ========== 编码转换分类 ==========
  { 
    value: '{{base64_encode:文本}}', 
    description: t('dynamicVariable.base64EncodeDesc'), 
    example: '5b2i5q2M', 
    usage: t('dynamicVariable.base64EncodeUsage'),
    category: 'encoding' 
  },
  { 
    value: '{{base64_decode:5b2i5q2M}}', 
    description: t('dynamicVariable.base64DecodeDesc'), 
    example: '文本', 
    usage: t('dynamicVariable.base64DecodeUsage'),
    category: 'encoding' 
  },
  { 
    value: '{{url_encode:文本}}', 
    description: t('dynamicVariable.urlEncodeDesc'), 
    example: '%E6%96%87%E6%9C%AC', 
    usage: t('dynamicVariable.urlEncodeUsage'),
    category: 'encoding' 
  },
  { 
    value: '{{url_decode:%E6%96%87%E6%9C%AC}}', 
    description: t('dynamicVariable.urlDecodeDesc'), 
    example: '文本', 
    usage: t('dynamicVariable.urlDecodeUsage'),
    category: 'encoding' 
  },
  { 
    value: '{{html_encode:<div>}}', 
    description: t('dynamicVariable.htmlEncodeDesc'), 
    example: '&lt;div&gt;', 
    usage: t('dynamicVariable.htmlEncodeUsage'),
    category: 'encoding' 
  },
  { 
    value: '{{html_decode:&lt;div&gt;}}', 
    description: t('dynamicVariable.htmlDecodeDesc'), 
    example: '<div>', 
    usage: t('dynamicVariable.htmlDecodeUsage'),
    category: 'encoding' 
  },
  { 
    value: '{{unicode_encode:文本}}', 
    description: t('dynamicVariable.unicodeEncodeDesc'), 
    example: '\\u6587\\u672c', 
    usage: t('dynamicVariable.unicodeEncodeUsage'),
    category: 'encoding' 
  },
  { 
    value: '{{unicode_decode:\\u6587\\u672c}}', 
    description: t('dynamicVariable.unicodeDecodeDesc'), 
    example: '文本', 
    usage: t('dynamicVariable.unicodeDecodeUsage'),
    category: 'encoding' 
  },
  { 
    value: '{{hex_encode:ABC}}', 
    description: t('dynamicVariable.hexEncodeDesc'), 
    example: '414243', 
    usage: t('dynamicVariable.hexEncodeUsage'),
    category: 'encoding' 
  },
  { 
    value: '{{hex_decode:414243}}', 
    description: t('dynamicVariable.hexDecodeDesc'), 
    example: 'ABC', 
    usage: t('dynamicVariable.hexDecodeUsage'),
    category: 'encoding' 
  },
  { 
    value: '{{char_code:A}}', 
    description: t('dynamicVariable.charCodeDesc'), 
    example: '65', 
    usage: t('dynamicVariable.charCodeUsage'),
    category: 'encoding' 
  },
  { 
    value: '{{char_from_code:65}}', 
    description: t('dynamicVariable.charFromCodeDesc'), 
    example: 'A', 
    usage: t('dynamicVariable.charFromCodeUsage'),
    category: 'encoding' 
  },

  // ========== 编程开发分类 ==========
  { 
    value: '{{iso_time}}', 
    description: t('dynamicVariable.isoTimeDesc'), 
    example: '2024-01-15T14:30:25+08:00', 
    usage: t('dynamicVariable.isoTimeUsage'),
    category: 'dev' 
  },
  { 
    value: '{{utc_time}}', 
    description: t('dynamicVariable.utcTimeDesc'), 
    example: '2024-01-15T06:30:25+00:00', 
    usage: t('dynamicVariable.utcTimeUsage'),
    category: 'dev' 
  },
  { 
    value: '{{rfc2822_time}}', 
    description: t('dynamicVariable.rfc2822TimeDesc'), 
    example: 'Mon, 15 Jan 2024 14:30:25 +0800', 
    usage: t('dynamicVariable.rfc2822TimeUsage'),
    category: 'dev' 
  },
  { 
    value: '{{http_time}}', 
    description: t('dynamicVariable.httpTimeDesc'), 
    example: 'Mon, 15 Jan 2024 06:30:25 GMT', 
    usage: t('dynamicVariable.httpTimeUsage'),
    category: 'dev' 
  },
  { 
    value: '{{md5:hello}}', 
    description: t('dynamicVariable.md5Desc'), 
    example: '5d41402abc4b...', 
    usage: t('dynamicVariable.md5Usage'),
    category: 'dev' 
  },
  { 
    value: '{{sha1:hello}}', 
    description: t('dynamicVariable.sha1Desc'), 
    example: 'aaf4c61ddcc5...', 
    usage: t('dynamicVariable.sha1Usage'),
    category: 'dev' 
  },
  { 
    value: '{{sha256:hello}}', 
    description: t('dynamicVariable.sha256Desc'), 
    example: '2cf24dba5...', 
    usage: t('dynamicVariable.sha256Usage'),
    category: 'dev' 
  },
  { 
    value: '{{sha512:hello}}', 
    description: t('dynamicVariable.sha512Desc'), 
    example: '9b71d224bd...', 
    usage: t('dynamicVariable.sha512Usage'),
    category: 'dev' 
  },
  { 
    value: '{{nanoid:21}}', 
    description: t('dynamicVariable.nanoidDesc'), 
    example: 'V1StGXR8_Z5jdHi6B-myT', 
    usage: t('dynamicVariable.nanoidUsage'),
    category: 'dev' 
  },
  { 
    value: '{{json_pretty:{"a":1}}}',
    description: t('dynamicVariable.jsonPrettyDesc'), 
    example: '{\n  "a": 1\n}', 
    usage: t('dynamicVariable.jsonPrettyUsage'),
    category: 'dev' 
  },
  { 
    value: '{{json_minify:{"a":1}}}',
    description: t('dynamicVariable.jsonMinifyDesc'), 
    example: '{"a":1}', 
    usage: t('dynamicVariable.jsonMinifyUsage'),
    category: 'dev' 
  },
  { 
    value: '{{format_number:1234.56:0.00}}', 
    description: t('dynamicVariable.formatNumberDesc'), 
    example: '1234.56', 
    usage: t('dynamicVariable.formatNumberUsage'),
    category: 'dev' 
  },
  { 
    value: '{{format_currency:1234.56:CNY}}', 
    description: t('dynamicVariable.formatCurrencyDesc'), 
    example: '¥1,234.56', 
    usage: t('dynamicVariable.formatCurrencyUsage'),
    category: 'dev' 
  },
  { 
    value: '{{format_percent:0.1234:2}}', 
    description: t('dynamicVariable.formatPercentDesc'), 
    example: '12.34%', 
    usage: t('dynamicVariable.formatPercentUsage'),
    category: 'dev' 
  },
  { 
    value: '{{format_filesize:1048576}}', 
    description: t('dynamicVariable.formatFilesizeDesc'), 
    example: '1.00 MB', 
    usage: t('dynamicVariable.formatFilesizeUsage'),
    category: 'dev' 
  },
  { 
    value: '{{format_duration:3661}}', 
    description: t('dynamicVariable.formatDurationDesc'), 
    example: '1小时 1分钟 1秒', 
    usage: t('dynamicVariable.formatDurationUsage'),
    category: 'dev' 
  },

  // ========== 人物信息分类 ==========
  { 
    value: '{{cn_name}}', 
    description: t('dynamicVariable.cnNameDesc'), 
    example: '张伟', 
    usage: t('dynamicVariable.cnNameUsage'),
    category: 'person' 
  },
  { 
    value: '{{cn_name_male}}', 
    description: t('dynamicVariable.cnNameMaleDesc'), 
    example: '王强', 
    usage: t('dynamicVariable.cnNameMaleUsage'),
    category: 'person' 
  },
  { 
    value: '{{cn_name_female}}', 
    description: t('dynamicVariable.cnNameFemaleDesc'), 
    example: '李芳', 
    usage: t('dynamicVariable.cnNameFemaleUsage'),
    category: 'person' 
  },
  { 
    value: '{{cn_surname}}', 
    description: t('dynamicVariable.cnSurnameDesc'), 
    example: '王', 
    usage: t('dynamicVariable.cnSurnameUsage'),
    category: 'person' 
  },
  { 
    value: '{{en_name}}', 
    description: t('dynamicVariable.enNameDesc'), 
    example: 'James Smith', 
    usage: t('dynamicVariable.enNameUsage'),
    category: 'person' 
  },
  { 
    value: '{{en_first_name}}', 
    description: t('dynamicVariable.enFirstNameDesc'), 
    example: 'James', 
    usage: t('dynamicVariable.enFirstNameUsage'),
    category: 'person' 
  },
  { 
    value: '{{en_last_name}}', 
    description: t('dynamicVariable.enLastNameDesc'), 
    example: 'Smith', 
    usage: t('dynamicVariable.enLastNameUsage'),
    category: 'person' 
  },
  { 
    value: '{{phone_cn}}', 
    description: t('dynamicVariable.phoneCnDesc'), 
    example: '13812345678', 
    usage: t('dynamicVariable.phoneCnUsage'),
    category: 'person' 
  },
  { 
    value: '{{email}}', 
    description: t('dynamicVariable.emailDesc'), 
    example: 'user@qq.com', 
    usage: t('dynamicVariable.emailUsage'),
    category: 'person' 
  },
  { 
    value: '{{blood_type}}', 
    description: t('dynamicVariable.bloodTypeDesc'), 
    example: 'A型', 
    usage: t('dynamicVariable.bloodTypeUsage'),
    category: 'person' 
  },
  { 
    value: '{{zodiac}}', 
    description: t('dynamicVariable.zodiacDesc'), 
    example: '白羊座', 
    usage: t('dynamicVariable.zodiacUsage'),
    category: 'person' 
  },
  { 
    value: '{{chinese_zodiac}}', 
    description: t('dynamicVariable.chineseZodiacDesc'), 
    example: '龙', 
    usage: t('dynamicVariable.chineseZodiacUsage'),
    category: 'person' 
  },
  { 
    value: '{{age:18:60}}', 
    description: t('dynamicVariable.ageDesc'), 
    example: '25', 
    usage: t('dynamicVariable.ageUsage'),
    category: 'person' 
  },
  { 
    value: '{{password:12}}', 
    description: t('dynamicVariable.passwordDesc'), 
    example: 'aB3xK9mPqRsT', 
    usage: t('dynamicVariable.passwordUsage'),
    category: 'person' 
  },
  { 
    value: '{{province_cn}}', 
    description: t('dynamicVariable.provinceCnDesc'), 
    example: '广东省', 
    usage: t('dynamicVariable.provinceCnUsage'),
    category: 'person' 
  },
  { 
    value: '{{city_cn}}', 
    description: t('dynamicVariable.cityCnDesc'), 
    example: '深圳', 
    usage: t('dynamicVariable.cityCnUsage'),
    category: 'person' 
  },
  { 
    value: '{{address_cn}}', 
    description: t('dynamicVariable.addressCnDesc'), 
    example: '广东省深圳市南山区...', 
    usage: t('dynamicVariable.addressCnUsage'),
    category: 'person' 
  },

  // ========== 文本处理分类 ==========
  { 
    value: '{{upper:hello world}}', 
    description: t('dynamicVariable.upperDesc'), 
    example: 'HELLO WORLD', 
    usage: t('dynamicVariable.upperUsage'),
    category: 'text' 
  },
  { 
    value: '{{lower:HELLO WORLD}}', 
    description: t('dynamicVariable.lowerDesc'), 
    example: 'hello world', 
    usage: t('dynamicVariable.lowerUsage'),
    category: 'text' 
  },
  { 
    value: '{{capitalize:hello world}}', 
    description: t('dynamicVariable.capitalizeDesc'), 
    example: 'Hello world', 
    usage: t('dynamicVariable.capitalizeUsage'),
    category: 'text' 
  },
  { 
    value: '{{title:hello world}}', 
    description: t('dynamicVariable.titleDesc'), 
    example: 'Hello World', 
    usage: t('dynamicVariable.titleUsage'),
    category: 'text' 
  },
  { 
    value: '{{reverse:hello world}}', 
    description: t('dynamicVariable.reverseDesc'), 
    example: 'dlrow olleh', 
    usage: t('dynamicVariable.reverseUsage'),
    category: 'text' 
  },
  { 
    value: '{{trim:  hello  }}', 
    description: t('dynamicVariable.trimDesc'), 
    example: 'hello', 
    usage: t('dynamicVariable.trimUsage'),
    category: 'text' 
  },
  { 
    value: '{{strip:hello world}}', 
    description: t('dynamicVariable.stripDesc'), 
    example: 'helloworld', 
    usage: t('dynamicVariable.stripUsage'),
    category: 'text' 
  },
  { 
    value: '{{length:hello world}}', 
    description: t('dynamicVariable.lengthDesc'), 
    example: '11', 
    usage: t('dynamicVariable.lengthUsage'),
    category: 'text' 
  },
  { 
    value: '{{word_count:hello world}}', 
    description: t('dynamicVariable.wordCountDesc'), 
    example: '2', 
    usage: t('dynamicVariable.wordCountUsage'),
    category: 'text' 
  },
  { 
    value: '{{char_count:hello world}}', 
    description: t('dynamicVariable.charCountDesc'), 
    example: '10', 
    usage: t('dynamicVariable.charCountUsage'),
    category: 'text' 
  },
  { 
    value: '{{substring:hello world:0:5}}', 
    description: t('dynamicVariable.substringDesc'), 
    example: 'hello', 
    usage: t('dynamicVariable.substringUsage'),
    category: 'text' 
  },
  { 
    value: '{{replace:hello world:world:rust}}', 
    description: t('dynamicVariable.replaceDesc'), 
    example: 'hello rust', 
    usage: t('dynamicVariable.replaceUsage'),
    category: 'text' 
  },
  { 
    value: '{{pad_left:hello:10:-}}', 
    description: t('dynamicVariable.padLeftDesc'), 
    example: '-----hello', 
    usage: t('dynamicVariable.padLeftUsage'),
    category: 'text' 
  },
  { 
    value: '{{pad_right:hello:10:-}}', 
    description: t('dynamicVariable.padRightDesc'), 
    example: 'hello-----', 
    usage: t('dynamicVariable.padRightUsage'),
    category: 'text' 
  },
  { 
    value: '{{truncate:hello world:5:...}}', 
    description: t('dynamicVariable.truncateDesc'), 
    example: 'hello...', 
    usage: t('dynamicVariable.truncateUsage'),
    category: 'text' 
  },
  { 
    value: '{{initials:Hello World}}', 
    description: t('dynamicVariable.initialsDesc'), 
    example: 'HW', 
    usage: t('dynamicVariable.initialsUsage'),
    category: 'text' 
  },
  { 
    value: '{{slug:Hello World}}', 
    description: t('dynamicVariable.slugDesc'), 
    example: 'hello-world', 
    usage: t('dynamicVariable.slugUsage'),
    category: 'text' 
  },
  { 
    value: '{{camel_case:hello world}}', 
    description: t('dynamicVariable.camelCaseDesc'), 
    example: 'helloWorld', 
    usage: t('dynamicVariable.camelCaseUsage'),
    category: 'text' 
  },
  { 
    value: '{{snake_case:Hello World}}', 
    description: t('dynamicVariable.snakeCaseDesc'), 
    example: 'hello_world', 
    usage: t('dynamicVariable.snakeCaseUsage'),
    category: 'text' 
  },
  { 
    value: '{{kebab_case:Hello World}}', 
    description: t('dynamicVariable.kebabCaseDesc'), 
    example: 'hello-world', 
    usage: t('dynamicVariable.kebabCaseUsage'),
    category: 'text' 
  },
  { 
    value: '{{pascal_case:hello world}}', 
    description: t('dynamicVariable.pascalCaseDesc'), 
    example: 'HelloWorld', 
    usage: t('dynamicVariable.pascalCaseUsage'),
    category: 'text' 
  },
  { 
    value: '{{escape_html:<div>}}', 
    description: t('dynamicVariable.escapeHtmlDesc'), 
    example: '&lt;div&gt;', 
    usage: t('dynamicVariable.escapeHtmlUsage'),
    category: 'text' 
  },
  { 
    value: '{{unescape_html:&lt;div&gt;}}', 
    description: t('dynamicVariable.unescapeHtmlDesc'), 
    example: '<div>', 
    usage: t('dynamicVariable.unescapeHtmlUsage'),
    category: 'text' 
  },
  { 
    value: '{{escape_json:Hello"World}}', 
    description: t('dynamicVariable.escapeJsonDesc'), 
    example: 'Hello\\"World', 
    usage: t('dynamicVariable.escapeJsonUsage'),
    category: 'text' 
  },

  // ========== 颜色相关分类 ==========
  { 
    value: '{{color}}', 
    description: t('dynamicVariable.colorDesc'), 
    example: '#a3f2c8', 
    usage: t('dynamicVariable.colorUsage'),
    category: 'color' 
  },
  { 
    value: '{{color_rgb}}', 
    description: t('dynamicVariable.colorRgbDesc'), 
    example: 'rgb(163, 242, 200)', 
    usage: t('dynamicVariable.colorRgbUsage'),
    category: 'color' 
  },
  { 
    value: '{{color_hsl}}', 
    description: t('dynamicVariable.colorHslDesc'), 
    example: 'hsl(145, 80%, 80%)', 
    usage: t('dynamicVariable.colorHslUsage'),
    category: 'color' 
  },
  { 
    value: '{{color_name}}', 
    description: t('dynamicVariable.colorNameDesc'), 
    example: 'Coral', 
    usage: t('dynamicVariable.colorNameUsage'),
    category: 'color' 
  },
  { 
    value: '{{hex_to_rgb:#ff6600}}', 
    description: t('dynamicVariable.hexToRgbDesc'), 
    example: 'rgb(255, 102, 0)', 
    usage: t('dynamicVariable.hexToRgbUsage'),
    category: 'color' 
  },
  { 
    value: '{{rgb_to_hex:255:102:0}}', 
    description: t('dynamicVariable.rgbToHexDesc'), 
    example: '#ff6600', 
    usage: t('dynamicVariable.rgbToHexUsage'),
    category: 'color' 
  },
  { 
    value: '{{color_palette:5}}', 
    description: t('dynamicVariable.colorPaletteDesc'), 
    example: '#a3f2c8, #...', 
    usage: t('dynamicVariable.colorPaletteUsage'),
    category: 'color' 
  },
  { 
    value: '{{color_lighten:#ff6600:20}}', 
    description: t('dynamicVariable.colorLightenDesc'), 
    example: '#ff9933', 
    usage: t('dynamicVariable.colorLightenUsage'),
    category: 'color' 
  },
  { 
    value: '{{color_darken:#ff6600:20}}', 
    description: t('dynamicVariable.colorDarkenDesc'), 
    example: '#cc5200', 
    usage: t('dynamicVariable.colorDarkenUsage'),
    category: 'color' 
  }
])

const filteredVariables = computed(() => {
  if (!searchQuery.value) return allVariables.value
  const query = searchQuery.value.toLowerCase()
  return allVariables.value.filter(v => 
    v.value.toLowerCase().includes(query) || 
    v.description.toLowerCase().includes(query)
  )
})

const categoryVariables = computed(() => {
  if (selectedCategory.value === 'all') return filteredVariables.value
  return filteredVariables.value.filter(v => v.category === selectedCategory.value)
})

// TODO M36：以下 12 个 computed 都是相同的 filter 模式，仅 category 不同。
// 后续应合并为单个 computed 返回 Map<category, variables[]>，
// 或提取为 useCategoryVariables(filteredVariables) composable，
// 避免为每个分类单独创建 computed（增加响应式追踪开销）。
const timeVariables = computed(() =>
  filteredVariables.value.filter(v => v.category === 'time')
)

const randomVariables = computed(() =>
  filteredVariables.value.filter(v => v.category === 'random')
)

const inputVariables = computed(() =>
  filteredVariables.value.filter(v => v.category === 'input')
)

const systemVariables = computed(() =>
  filteredVariables.value.filter(v => v.category === 'system')
)

const networkVariables = computed(() =>
  filteredVariables.value.filter(v => v.category === 'network')
)

const calculatorVariables = computed(() =>
  filteredVariables.value.filter(v => v.category === 'calculator')
)

const encodingVariables = computed(() =>
  filteredVariables.value.filter(v => v.category === 'encoding')
)

const devVariables = computed(() =>
  filteredVariables.value.filter(v => v.category === 'dev')
)

const personVariables = computed(() =>
  filteredVariables.value.filter(v => v.category === 'person')
)

const textVariables = computed(() =>
  filteredVariables.value.filter(v => v.category === 'text')
)

const colorVariables = computed(() =>
  filteredVariables.value.filter(v => v.category === 'color')
)

const getCategoryCount = (category) => {
  if (category === 'all') return filteredVariables.value.length
  return filteredVariables.value.filter(v => v.category === category).length
}

const handleSelect = (value) => {
  emit('select', value)
}

/**
 * 重置面板状态（可选，由父组件调用）
 */
const reset = () => {
  searchQuery.value = ''
  selectedCategory.value = 'all'
}

defineExpose({
  reset
})
</script>

<style scoped>
.dynamic-variable-panel {
  margin: 0;
  padding: 0;
  display: flex;
  flex-direction: column;
  height: 100%;
  width: 100%;
}

/* 使用提示区域 */
.usage-tip {
  display: flex;
  align-items: center;
  padding: var(--spacing-sm) var(--spacing-md);
  margin-bottom: var(--spacing-md);
  background: var(--accent-color-light);
  border-left: var(--border-width-accent) solid var(--accent-color);
  border-radius: var(--border-radius-small);
}

.tip-icon {
  color: var(--accent-color);
  margin-right: var(--spacing-sm);
  flex-shrink: 0;
}

.tip-text {
  font-size: var(--font-size-md);
  color: var(--fg-color);
}

/* 搜索框 */
.search-input {
  margin-bottom: var(--spacing-md);
  flex-shrink: 0;
}

/* ============================================================
 * 视觉差异覆盖
 * 结构性样式（布局/间距/响应式）已抽取到全局 variable-panel.css，
 * 此处仅保留与 DynamicVariableDialog.vue 不同的视觉属性。
 * scoped 编译后特异性 (0,2,0) 自动覆盖全局 (0,1,0)。
 * ============================================================ */

.category-sidebar {
  background: var(--bg-color-secondary);
  border-radius: var(--border-radius);
}

.category-item {
  border-radius: var(--border-radius-medium);
}

.category-item:not(.active):hover {
  background: var(--hover-color);
}

.category-count {
  background: var(--hover-color);
  color: var(--text-secondary);
}

.category-title {
  color: var(--text-secondary);
}

.variable-item {
  background: var(--bg-color);
  border-radius: var(--border-radius-medium);
}

.variable-item:hover {
  background: var(--accent-color-light);
  border-color: var(--accent-color);
}

.variable-desc-short {
  color: var(--fg-color);
}

.item-row-2 {
  color: var(--text-secondary);
}
</style>
