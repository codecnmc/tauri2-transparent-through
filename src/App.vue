<!--
 * @Author: 羊驼
 * @Date: 2026-04-16 16:15:36
 * @LastEditors: 羊驼
 * @LastEditTime: 2026-04-16 16:46:52
 * @Description: file content
-->
<script setup>
import { onBeforeMount, onMounted, ref } from "vue";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { invoke } from "@tauri-apps/api/core";
import { TauriEvent } from "@tauri-apps/api/event";
let window = null;
// 监听鼠标移动事件
onMounted(async () => {
  // 全局禁用所有默认右键菜单
  document.addEventListener(
    "contextmenu",
    (e) => {
      e.preventDefault(); // 阻止默认菜单
      // e.stopPropagation();
    },
    { capture: true },
  ); // 捕获模式，确保优先执行
  window = await getCurrentWindow();
  await invoke("start_global_mouse_stream", window);
  window.setIgnoreCursorEvents(true);
  // 做多个dom的事件监听 先做一个demo
  // 将dom坐标转换成真实坐标 判断是否忽视 自定义mounseEnter与leave
  let doms = [document.querySelector(".content"), document.querySelector(".menu")];
  let innerPos = await window.innerPosition();
  // 判断是否拖拽了窗口
  window.listen(TauriEvent.WINDOW_MOVED, async () => {
    innerPos = await window.innerPosition();
  });
  let domsEvents = async (doms, payload) => {
    if (!doms || doms.length === 0) {
      return;
    }
    let { x: payloadX, y: payloadY } = payload;
    let isEnter = [];
    for (let dom of doms) {
      let rect = dom.getBoundingClientRect();
      let { width, height } = rect;
      const globalX = innerPos.x + rect.left;
      const globalY = innerPos.y + rect.top;
      // 判断是否进入了dom的范围
      if (payloadX >= globalX && payloadX <= globalX + width && payloadY >= globalY && payloadY <= globalY + height) {
        isEnter.push(true);
      } else {
        isEnter.push(false);
      }
    }
    window.setIgnoreCursorEvents(!isEnter.includes(true));
  };

  window.listen("device-mouse-move", async ({ payload }) => {
    domsEvents(doms, JSON.parse(payload));
  });
});

onBeforeMount(async () => {
  await invoke("stop_global_mouse_stream");
});
</script>

<template>
  <main class="container">
    <div class="menu">菜单</div>
    <div class="content" data-tauri-drag-region>拖拽区域/焦点区域</div>
  </main>
</template>

<style scoped></style>
<style>
:root {
  margin: 0;
  padding: 0;
  overflow: hidden;
  font-family: Inter, Avenir, Helvetica, Arial, sans-serif;
  font-size: 16px;
  line-height: 24px;
  font-weight: 400;

  color: #0f0f0f;
  background-color: transparent;

  font-synthesis: none;
  text-rendering: optimizeLegibility;
  -webkit-font-smoothing: antialiased;
  -moz-osx-font-smoothing: grayscale;
  -webkit-text-size-adjust: 100%;
  width: 100vw;
  height: 100vh;
  display: flex;
  justify-content: center;
  align-items: center;
  pointer-events: none;
  border:1px solid red;
}

.container {
  width: fit-content;
  height: fit-content;
}

.content {
  width: 150px;
  height: 150px;
  background: #fff;
  display: flex;
  justify-content: center;
  align-items: center;
  text-align: center;
  pointer-events: all;
  cursor: pointer;
  user-select: none;
}
.content:hover {
  background: #0f0f0f;
  color: #fff;
}
.menu {
  position: absolute;
  background: #fff;
  width: 150px;
  height: 40px;
  line-height: 40px;
  text-align: center;
  top: 32%;
  transform: translateY(-50%);
  cursor: pointer;
  pointer-events: all;
  user-select: none;
}
.menu:hover {
  background: #0f0f0f;
  color: #fff;
}
</style>
