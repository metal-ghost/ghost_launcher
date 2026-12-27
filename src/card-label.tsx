import React, {useLayoutEffect, useRef} from 'react';
import {labelEffect} from './label-effect';

export const cardLabelStyles = ['Plain', 'Border', 'Line above', 'Hidden'];

type Props = {
  name: string;
  appearance: {
    labelStyle: string;
    labelAutoScale: boolean;
    labelEffect: string;
    labelEffectIntensity: number;
    fontSize: number;
    fontFamily: string;
  };
};

export function CardLabel({name, appearance}: Props) {
  const {labelStyle, labelAutoScale, labelEffect: effect, labelEffectIntensity, fontSize, fontFamily} = appearance;
  const ref = useRef<HTMLSpanElement>(null);

  useLayoutEffect(() => {
    const label = ref.current;
    const container = label?.parentElement;
    if (!labelAutoScale || !label || !container || typeof ResizeObserver === 'undefined') return;

    let active = true;
    const fit = () => {
      if (!active) return;
      label.style.removeProperty('font-size');
      if (!label.clientWidth) return;
      const base = parseFloat(getComputedStyle(label).fontSize) || fontSize;
      const style = getComputedStyle(label);
      const padding = (parseFloat(style.paddingTop) || 0) + (parseFloat(style.paddingBottom) || 0);
      const fits = (size: number) => label.scrollWidth <= label.clientWidth &&
        label.scrollHeight <= Math.ceil(size * 2.5 + padding);
      if (fits(base)) return;
      let low = 1, high = Math.ceil(base * 4) - 1;
      while (low < high) {
        const step = Math.ceil((low + high) / 2);
        label.style.fontSize = step / 4 + 'px';
        if (fits(step / 4)) low = step;
        else high = step - 1;
      }
      label.style.fontSize = low / 4 + 'px';
    };
    let lastWidth = -1;
    const observer = new ResizeObserver(([entry]) => {
      if (entry.contentRect.width === lastWidth) return;
      lastWidth = entry.contentRect.width;
      fit();
    });
    observer.observe(container);
    fit();
    document.fonts?.ready.then(fit);
    return () => {
      active = false;
      observer.disconnect();
      label.style.removeProperty('font-size');
    };
  }, [name, labelStyle, labelAutoScale, fontSize, fontFamily]);

  if (labelStyle === 'Hidden') return null;
  return <span ref={ref} className="card-label" data-label-style={labelStyle} data-auto-scale={labelAutoScale} title={name}
    style={labelEffect(effect, labelEffectIntensity)}>{name}</span>;
}
