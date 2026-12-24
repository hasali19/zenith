import type { Component } from "solid-js";

declare module "@solidjs/web" {
  namespace JSX {
    interface IntrinsicElements {
      "cast-media-player": any;
    }
  }
}

export const CastMediaPlayer: Component = () => (
  <cast-media-player></cast-media-player>
);
