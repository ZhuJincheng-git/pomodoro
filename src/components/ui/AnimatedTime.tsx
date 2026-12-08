import { cn } from '@/lib/cn';

export interface AnimatedTimeProps {
  text: string;
  /** Animate characters that changed since the previous render. */
  animate: boolean;
  className?: string;
  role?: 'timer';
  ariaLabel?: string;
}

/**
 * Renders the clock as individual characters. Changing a character changes its
 * React key, which remounts the span and therefore restarts the CSS fade — the
 * same "flip only what changed" effect as the reference implementation but
 * without imperative DOM writes.
 */
export function AnimatedTime({
  text,
  animate,
  className,
  role,
  ariaLabel,
}: AnimatedTimeProps): React.JSX.Element {
  return (
    <div className={cn(className)} role={role} aria-label={ariaLabel}>
      {Array.from(text).map((char, index) => (
        <span key={`${index}-${char}`} className={cn('ch', animate && 'anim')}>
          {char}
        </span>
      ))}
    </div>
  );
}
