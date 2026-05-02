/** @type {import('tailwindcss').Config} */
module.exports = {
  content: ["./src/**/*.rs", "./style/**/*.css"],
  theme: {
    extend: {
      colors: {
        steam: {
          deepest: "#0D1117",
          surface: "#1B2838",
          elevated: "#2A475E",
          accent: "#66C0F4",
          "accent-glow": "#66C0F480",
          green: "#4C6B22",
          "green-bright": "#A4D007",
          neon: "#00F0FF",
          purple: "#B800FF",
          "text-primary": "#C7D5E0",
          "text-secondary": "#8F98A0",
          "text-muted": "#556772",
          "review-positive": "#66C0F4",
          "review-mixed": "#B9A044",
          "review-negative": "#C35C2C",
        },
      },
      fontFamily: {
        sans: ["Inter", "system-ui", "sans-serif"],
        mono: ["JetBrains Mono", "monospace"],
      },
    },
  },
  plugins: [],
};
