// Compiled by import-sprites.ps1. Pixels are packed, unpremultiplied ARGB.
using System;
using System.Collections.Generic;

public sealed class StrikerGrid
{
    public string Report = "";
    public int IdleHeight;
    readonly int[] pixels;
    readonly int stride;
    readonly Box[] poses = new Box[16];
    struct Box {
        public int x, y, w, h;
    }

    // Find the nearest empty gutter, allowing irregular row and column spacing.
    // Columns are measured independently within each row.
    static int[] Dividers(int[] counts) {
        int n = counts.Length;
        int[] cuts = {0, 0, 0, 0, n};
        for (int i = 1; i <= 3; ++i) {
            int mid = n * i / 4, best = int.MaxValue;
            for (int j = mid - n / 12; j <= mid + n / 12; ++j) {
                int score = (counts[j] + counts[j - 1]) * n + Math.Abs(j - mid);
                if (score < best) { best = score; cuts[i] = j; }
            }
        }
        return cuts;
    }

    public StrikerGrid(int[] argb, int width, int height) {
        if (width < 128 || height < 128 || width * height != argb.Length)
            throw new ArgumentException("Expected a transparent 4x4 sprite sheet.");
        pixels = argb;
        stride = width;
        int[] rows = new int[height];
        int count = 0;
        for (int i = 0; i < pixels.Length; ++i) {
            if ((uint)pixels[i] >> 24 < 88) { pixels[i] = 0; continue; }
            pixels[i] |= unchecked((int)0xff000000);
            ++count;
            ++rows[i / width];
        }
        if (count > pixels.Length * 0.85)
            throw new ArgumentException("Background is opaque. Export a transparent PNG.");
        int[] ys = Dividers(rows);
        for (int r = 0; r < 4; ++r) {
            int[] cols = new int[width];
            for (int y = ys[r]; y < ys[r + 1]; ++y)
                for (int x = 0; x < width; ++x)
                    if (pixels[y * width + x] != 0) ++cols[x];
            int[] xs = Dividers(cols);
            for (int c = 0; c < 4; ++c) {
                int i = 4 * r + c;
                int left = width, right = -1, top = height, bottom = -1, area = 0;
                for (int y = ys[r]; y < ys[r + 1]; ++y)
                    for (int x = xs[c]; x < xs[c + 1]; ++x) {
                        if (pixels[y * width + x] == 0) continue;
                        left = Math.Min(left, x); right = Math.Max(right, x);
                        top = Math.Min(top, y); bottom = Math.Max(bottom, y);
                        ++area;
                    }
                if (area < width * height / 1600 || area < 32)
                    throw new ArgumentException("Empty or very small pose at cell " + i);
                if (left == xs[c] || right == xs[c + 1] - 1 ||
                    top == ys[r] || bottom == ys[r + 1] - 1)
                    Report += "Check source crop at cell " + i + ". ";
                poses[i] = new Box { x = left, y = top, w = right-left+1, h = bottom-top+1 };
            }
        }
    }

    // Quantize all poses to one contrast-aware palette. Weigh frequent shades
    // more strongly while preserving small saturated accents and highlights.
    static int Channel(int key, int shift) { return (key >> shift) & 15; }
    static int Distance(int a, int b) {
        int r = Channel(a,8) - Channel(b,8), g = Channel(a,4) - Channel(b,4);
        int blue = Channel(a,0) - Channel(b,0);
        return 3*r*r + 4*g*g + 2*blue*blue;
    }
    static int Key(int p) {
        return ((p >> 12) & 0xf00) | ((p >> 8) & 0xf0) | ((p >> 4) & 15);
    }
    static int[] Palette(StrikerGrid grid) {
        int[] count = new int[4096], nearest = new int[4096], distance = new int[4096];
        long[] red = new long[4096], green = new long[4096], blue = new long[4096];
        foreach (int p in grid.pixels) {
            if (p == 0) continue;
            int k = Key(p);
            ++count[k]; red[k] += (p >> 16) & 255;
            green[k] += (p >> 8) & 255; blue[k] += p & 255;
        }
        for (int i = 0; i < count.Length; ++i) distance[i] = 4096;
        for (int n = 0; n < 64; ++n) {
            double best = 0;
            int pick = -1;
            for (int k = 0; k < count.Length; ++k) {
                double score = distance[k] * Math.Sqrt(Math.Sqrt(count[k]));
                if (score > best) { best = score; pick = k; }
            }
            if (pick < 0) break;
            int rgb = unchecked((int)0xff000000) | (int)(red[pick]/count[pick]) << 16
                | (int)(green[pick]/count[pick]) << 8 | (int)(blue[pick]/count[pick]);
            for (int k = 0; k < count.Length; ++k) {
                int d = Distance(k, pick);
                if (d < distance[k]) { distance[k] = d; nearest[k] = rgb; }
            }
        }
        return nearest;
    }

    double Scale(int target, bool casts) {
        var standing = new List<int>();
        double limit = double.MaxValue;
        for (int i = 0; i < poses.Length; ++i) {
            Box b = poses[i];
            if (casts || i == 0 || i == 1 || i == 8) standing.Add(b.h);
            limit = Math.Min(limit, Math.Min(122.0 / b.w, 112.0 / b.h));
        }
        standing.Sort();
        double scale = (double)target / standing[standing.Count / 2];
        if (scale > limit) Report += "Reduced uniform scale to keep all poses inside cells. ";
        return Math.Min(scale, limit);
    }

    static readonly int[] Frames = {
        0,1,0,1,   4,5,6,7,   4,12,12,7,   8,9,10,11,   2,2,1,0,   3,3,3,3,
        8,13,10,11,   1,12,14,7,   8,14,15,11,   1,13,15,0
    };

    public int[] Bake(StrikerGrid casts, int height, int[] airborne) {
        double scale = Scale(height, false);
        IdleHeight = (int)Math.Round(poses[0].h * scale);
        double castScale = casts == null ? scale : casts.Scale(IdleHeight, true);
        // The base palette and first six rows stay byte-identical when casts arrive.
        int[] colors = Palette(this);
        int[] result = new int[512 * 1280];
        for (int f = 0; f < 40; ++f) {
            bool expanded = f >= 24 && casts != null;
            bool floating = airborne != null && Array.IndexOf(airborne, f) >= 0;
            StrikerGrid src = expanded ? casts : this;
            Box b = src.poses[expanded ? f - 24 : Frames[f]];
            double factor = expanded ? castScale : scale;
            int w = (int)Math.Round(b.w * factor), h = (int)Math.Round(b.h * factor);
            int x0 = (128 - w) / 2, y0 = floating ? (128 - h) / 2 : 115 - h;
            if (w < 1 || h < 1 || x0 < 2 || y0 < 2 || x0+w > 126 || y0+h > 126)
                throw new ArgumentException("Output frame outside safe margins: " + f);
            int origin = (f / 4) * 128 * 512 + (f % 4) * 128;
            if (!floating) {
                for (int y = -4; y <= 4; ++y)
                    for (int x = -28; x <= 28; ++x)
                        if (x*x / 812.0 + y*y / 24.0 <= 1)
                            result[origin + (116+y)*512 + 64+x] = 0x69090e18;
            }
            int drawn = 0;
            for (int y = 0; y < h; ++y)
                for (int x = 0; x < w; ++x) {
                    int sx = b.x + (2*x+1)*b.w/(2*w);
                    int sy = b.y + (2*y+1)*b.h/(2*h);
                    int p = src.pixels[sy * src.stride + sx];
                    if (p == 0) continue;
                    result[origin + (y0+y)*512 + x0+x] = colors[Key(p)];
                    ++drawn;
                }
            if (drawn < 32) throw new ArgumentException("Empty output frame " + f);
        }
        return result;
    }
}
