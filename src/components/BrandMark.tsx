export function BrandMark({ size = 28 }: { readonly size?: number }) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 32 32"
      aria-hidden="true"
      className="shrink-0"
    >
      <rect width="32" height="32" rx="7" fill="#161513" />
      <path
        d="M17.1 17.1a7.9 7.9 0 0 1 7.9-7.9"
        fill="none"
        stroke="#7d93ff"
        strokeWidth="2.2"
      />
      <path
        d="M7 7h18v18H7z M7 17.1h10.1V25"
        fill="none"
        stroke="#f4f1ea"
        strokeWidth="2.2"
      />
    </svg>
  );
}
