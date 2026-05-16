import { ref } from 'vue'

const logs = ref([])
const MAX_LOGS = 200

let idCounter = 0

export function useDebug() {
  function log(category, message, data = null) {
    logs.value.push({
      id: idCounter++,
      timestamp: new Date().toLocaleTimeString('en-US', { hour12: false, fractionalSecondDigits: 3 }),
      category,
      message,
      data,
    })
    if (logs.value.length > MAX_LOGS) {
      logs.value.splice(0, logs.value.length - MAX_LOGS)
    }
  }

  function clear() {
    logs.value = []
  }

  return { logs, log, clear }
}
