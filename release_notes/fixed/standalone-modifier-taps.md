gpui: Standalone modifier keystrokes are no longer synthesized after pointer,
touch, gesture, or Caps Lock input, across window activation changes, or while
a window is inactive. Synthesizing a standalone modifier tap now switches input
modality to keyboard so focus-visible styling and hover suppression update.
