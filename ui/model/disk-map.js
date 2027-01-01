const headerHeight = 14;

function project(rect, frame) {
  return {
    x: frame.x + rect.x * frame.scaleX,
    y: frame.y + rect.y * frame.scaleY,
    w: rect.width * frame.scaleX,
    h: rect.height * frame.scaleY,
  };
}

function sameRegion(a, b) {
  return a.x === b.x && a.y === b.y && a.width === b.width && a.height === b.height;
}

export function layoutDiskMap(scope, width, height) {
  const base = { x: 0, y: 0, scaleX: width, scaleY: height };
  const boxes = new Map();
  const groups = [];

  for (const { path, parent, rect, size } of scope.regions ?? []) {
    const parentBox = boxes.get(parent);
    const frame = parentBox?.frame ?? base;
    if (parentBox?.group && sameRegion(rect, parentBox.rect)) {
      const group = parentBox.group;
      group.path = path;
      group.size = size;
      boxes.set(path, { rect, frame, group });
      continue;
    }

    const { x, y, w, h } = project(rect, frame);
    if (w < 72 || h < headerHeight * 3) {
      boxes.set(path, { rect, frame });
      continue;
    }

    const group = { x, y, w, h, headerHeight, path, start: path, size };
    groups.push(group);
    const inset = 3;
    const scaleX = frame.scaleX * (w - 2 * inset) / w;
    const scaleY = frame.scaleY * (h - headerHeight - inset) / h;
    boxes.set(path, {
      rect,
      group,
      frame: {
        x: x + inset - rect.x * scaleX,
        y: y + headerHeight - rect.y * scaleY,
        scaleX,
        scaleY,
      },
    });
  }

  const frames = new Map();
  function frameFor(path) {
    if (frames.has(path)) return frames.get(path);
    let ancestor = path;
    let box = boxes.get(ancestor);
    while (!box && ancestor.length > scope.path.length) {
      ancestor = ancestor.slice(0, ancestor.lastIndexOf('\\'));
      box = boxes.get(ancestor);
    }
    const frame = box?.frame ?? base;
    frames.set(path, frame);
    return frame;
  }

  const tiles = scope.tiles.map((tile) => {
    const path = tile.row?.is_dir ? tile.row.path : tile.parent;
    const { x, y, w, h } = project(tile, frameFor(path));
    const gap = w >= 5 && h >= 5 ? 0.6 : 0;
    return { x, y, w: w - gap, h: h - gap };
  });
  return { tiles, groups };
}
