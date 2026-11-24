<script setup lang="ts">
import { ref } from 'vue'
import { invoke } from '@tauri-apps/api/core'

const left = ref(2)
const right = ref(3)
const result = ref<number | null>(null)
const error = ref<string | null>(null)

async function calculate() {
  error.value = null
  try {
    result.value = await invoke<number>('add', {
      left: left.value,
      right: right.value,
    })
  } catch (e) {
    result.value = null
    error.value = String(e)
  }
}
</script>

<template>
  <main class="container">
    <h1>DuneBrain</h1>
    <p class="subtitle">Vue 3 + Vite + Tauri 2 · gnullvm toolchain</p>

    <div class="card">
      <p class="hint">调用 Rust 后端的 <code>add</code> 命令冒烟测试：</p>
      <div class="row">
        <input v-model.number="left" type="number" />
        <span>+</span>
        <input v-model.number="right" type="number" />
        <button type="button" @click="calculate">=</button>
        <strong>{{ result ?? '?' }}</strong>
      </div>
      <p v-if="error" class="error">{{ error }}</p>
    </div>
  </main>
</template>
