import { defineConfig } from 'vitepress';

export default defineConfig({
  base: '/trellis-card/',
  cleanUrls: true,
  ignoreDeadLinks: true,
  srcExclude: [],
  rewrites: {
    'index.en.md': 'en/index.md',
  },
  locales: {
    root: {
      label: '简体中文',
      lang: 'zh-CN',
      title: 'trellis-card',
      description: 'Rust 高性能结构化卡片处理工具',
      themeConfig: {
        nav: [
          { text: '首页', link: '/' },
          
          { text: 'GitHub', link: 'https://github.com/jiozhaoyue/trellis-card' },
        ],
      },
    },
    en: {
      label: 'English',
      lang: 'en-US',
      title: 'trellis-card',
      description: 'High-Performance Rust Structured Card Toolkit',
      themeConfig: {
        nav: [
          { text: 'Home', link: '/en/' },
          { text: 'GitHub', link: 'https://github.com/jiozhaoyue/trellis-card' },
        ],
      },
    },
  },
  themeConfig: {
    search: { provider: 'local' },
    socialLinks: [{ icon: 'github', link: 'https://github.com/jiozhaoyue/trellis-card' }],
  },
});
