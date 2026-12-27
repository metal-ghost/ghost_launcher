import React, {useEffect, useRef} from 'react';

type Props = {src: string; alt: string; fit?: 'contain' | 'cover'};

export function ResampledIcon({src, alt, fit = 'contain'}: Props) {
  const imageRef = useRef<HTMLImageElement>(null);
  const canvasRef = useRef<HTMLCanvasElement>(null);

  useEffect(() => {
    const image = imageRef.current;
    const canvas = canvasRef.current;
    if (!image || !canvas) return;
    const context = canvas.getContext('2d');
    if (!context) return;

    let drawnWidth = 0;
    let drawnHeight = 0;
    const redraw = () => {
      if (!image.complete || !image.naturalWidth || !image.naturalHeight) return;
      const density = window.devicePixelRatio || 1;
      const width = Math.round(image.clientWidth * density);
      const height = Math.round(image.clientHeight * density);
      if (!width || !height || (width === drawnWidth && height === drawnHeight)) return;

      canvas.width = width;
      canvas.height = height;
      const fitScale = fit === 'cover' ? Math.max : Math.min;
      const scale = fitScale(width / image.naturalWidth, height / image.naturalHeight);
      const drawnImageWidth = image.naturalWidth * scale;
      const drawnImageHeight = image.naturalHeight * scale;
      context.imageSmoothingEnabled = true;
      context.imageSmoothingQuality = 'high';
      context.drawImage(image, (width - drawnImageWidth) / 2, (height - drawnImageHeight) / 2,
        drawnImageWidth, drawnImageHeight);
      drawnWidth = width;
      drawnHeight = height;
      canvas.dataset.drawn = 'true';
    };
    const observer = typeof ResizeObserver === 'undefined' ? null : new ResizeObserver(redraw);
    observer?.observe(image, {box: 'device-pixel-content-box'});
    window.addEventListener('resize', redraw);
    image.addEventListener('load', redraw);
    redraw();
    return () => {
      observer?.disconnect();
      window.removeEventListener('resize', redraw);
      image.removeEventListener('load', redraw);
      delete canvas.dataset.drawn;
      canvas.width = 0;
      canvas.height = 0;
    };
  }, [src, fit]);

  return <span className="resampled-icon">
    <img ref={imageRef} src={src} alt={alt} draggable={false}/>
    <canvas ref={canvasRef} aria-hidden="true"/>
  </span>;
}
