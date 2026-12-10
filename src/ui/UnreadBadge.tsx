/** Unread counter: 1 to 9, then "9+". */
export function UnreadBadge({ count }: { count: number }) {
  if (count <= 0) return null;
  return (
    <span className="unread" aria-label={`${count} ungelesen`}>
      {count > 9 ? "9+" : count}
    </span>
  );
}
