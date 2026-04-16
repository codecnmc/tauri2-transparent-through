# tauri2 透明穿透的demo功能
官方没有实现像electron那样 关闭了穿透还能识别到mousemove的事件 

本demo只测了windows系统 其他系统没有测试 优化了监听鼠标事件的性能 以及拖拽窗口的性能。 开放command 鼠标移动监听开启 与鼠标移动监听关闭

核心思路是捕捉到系统的鼠标事件去判断是否经过 dom获取在窗口的位置+window的偏移量=真实屏幕坐标

核心库：rdev

1. Cargo.toml 加依赖库
```javascript
rdev = "0.5.3"
```

2. capabilities/default.json 添加鼠标穿透权限与拖拽权限

```json
{
  "$schema": "../gen/schemas/desktop-schema.json",
  "identifier": "default",
  "description": "Capability for the main window",
  "windows": ["main"],
  "permissions": ["core:default", "opener:default", "core:window:allow-start-dragging", "core:window:allow-set-ignore-cursor-events"]
}
```
3. 添加脚本利用rust开启新的线程去监听鼠标事件 核心代码在src-tauri\src 文件 bin\mouse_worker.rs  mouse.rs 防止调试的时候一直监听鼠标事件 很卡

4. 前端实现对应dom移入开放监听鼠标事件 以及页面关闭关闭监听鼠标事件 src\App.vue

5. 感谢老哥提供了这个demo  https://github.com/Xinyu-Li-123/tauri-clickthrough-demo 


![tauri-transparent-through](./pictures/tauri-transparent-through.gif)

