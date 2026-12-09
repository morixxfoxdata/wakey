// Renders the 1024px app icon PNG: an eye on a dark rounded square.
// usage: swift scripts/make-icon.swift out.png
import AppKit

let out = CommandLine.arguments[1]
let size: CGFloat = 1024
let img = NSImage(size: NSSize(width: size, height: size))
img.lockFocus()

// macOS icon grid: ~824px body centered in 1024 canvas.
let inset: CGFloat = 100
let rect = NSRect(x: inset, y: inset, width: size - inset * 2, height: size - inset * 2)
let body = NSBezierPath(roundedRect: rect, xRadius: 185, yRadius: 185)
NSGradient(colors: [
    NSColor(calibratedRed: 0.16, green: 0.18, blue: 0.30, alpha: 1),
    NSColor(calibratedRed: 0.05, green: 0.06, blue: 0.12, alpha: 1),
])!.draw(in: body, angle: -90)

let config = NSImage.SymbolConfiguration(pointSize: 470, weight: .medium)
    .applying(.init(paletteColors: [NSColor(calibratedRed: 1.0, green: 0.80, blue: 0.35, alpha: 1)]))
if let eye = NSImage(systemSymbolName: "eye.fill", accessibilityDescription: nil)?
    .withSymbolConfiguration(config) {
    let s = eye.size
    eye.draw(in: NSRect(x: (size - s.width) / 2, y: (size - s.height) / 2, width: s.width, height: s.height))
}

img.unlockFocus()
let rep = NSBitmapImageRep(data: img.tiffRepresentation!)!
try! rep.representation(using: .png, properties: [:])!.write(to: URL(fileURLWithPath: out))
