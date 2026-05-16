const store = {}
Object.defineProperty(globalThis, 'localStorage', {
  value: {
    getItem(key) {
      return store[key] ?? null
    },
    setItem(key, value) {
      store[key] = String(value)
    },
    removeItem(key) {
      delete store[key]
    },
    clear() {
      for (const key of Object.keys(store)) {
        delete store[key]
      }
    },
  },
  writable: true,
  configurable: true,
})
