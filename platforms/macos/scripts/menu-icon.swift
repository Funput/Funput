// Draws Funput's input-source icon (Funput/MenuIcon.tiff) from the monochrome logo.
//
// The icon follows Apple's own input sources (Pinyin, Vietnamese Telex): a rounded square
// filling a 16 pt canvas, drawn at 1x and 2x, with the glyph cut out of it. Info.plist marks
// it as a template (`TISIconIsTemplate`), so macOS keeps only its alpha and tints it for
// light and dark menu bars itself.
//
// The logo's three strokes are separated by hairline cuts that vanish at 16 px, so the cuts
// are widened here. That is the only change made to the logo's shape.
//
// Run through render-menu-icon.sh; arguments: <logo.svg> <out.tiff>.
import AppKit

/// Canvas size in points; Apple's input-source icons are 16 pt.
let points = 16
/// Corner radius as a share of the side, measured from Apple's Vietnamese Telex icon (5 px of 32).
let cornerShare = 5.0 / 32.0
/// Height of the cut-out logo as a share of the side.
let logoShare = 0.78
/// Extra width given to each cut between the strokes, in points.
let cutWidth = 0.75

let arguments = CommandLine.arguments
guard arguments.count == 3 else {
    FileHandle.standardError.write("usage: menu-icon <logo.svg> <out.tiff>\n".data(using: .utf8)!)
    exit(2)
}

/// The logo's outlines. The monochrome SVG is made of polygons only (M, L and Z commands)
/// on a 1024 unit canvas whose y axis points down.
func logoOutlines(svg: String) -> [CGPath] {
    let attribute = try! NSRegularExpression(pattern: "\\sd=\"([^\"]+)\"")
    let range = NSRange(svg.startIndex..., in: svg)
    return attribute.matches(in: svg, range: range).map { match in
        let data = String(svg[Range(match.range(at: 1), in: svg)!])
        let path = CGMutablePath()
        let scanner = Scanner(string: data)
        while !scanner.isAtEnd {
            guard let command = scanner.scanCharacter() else { break }
            if command == "Z" {
                path.closeSubpath()
                continue
            }
            guard let x = scanner.scanDouble(), let y = scanner.scanDouble() else {
                fatalError("unsupported path data near \(command) in \(arguments[1])")
            }
            let point = CGPoint(x: x, y: 1024 - y)
            switch command {
            case "M": path.move(to: point)
            case "L": path.addLine(to: point)
            default: fatalError("unsupported path command \(command) in \(arguments[1])")
            }
        }
        return path
    }
}

/// One representation of the icon, `scale` pixels per point, black on clear.
func drawIcon(_ outlines: [CGPath], scale: Int) -> NSBitmapImageRep {
    let side = points * scale
    let rep = NSBitmapImageRep(
        bitmapDataPlanes: nil, pixelsWide: side, pixelsHigh: side, bitsPerSample: 8,
        samplesPerPixel: 4, hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB,
        bytesPerRow: 0, bitsPerPixel: 0
    )!
    let context = NSGraphicsContext(bitmapImageRep: rep)!.cgContext
    let size = CGFloat(side)
    let radius = size * cornerShare
    let black = NSColor.black.cgColor

    context.addPath(CGPath(
        roundedRect: CGRect(x: 0, y: 0, width: size, height: size),
        cornerWidth: radius, cornerHeight: radius, transform: nil
    ))
    context.setFillColor(black)
    context.fillPath()

    let bounds = outlines.reduce(CGRect.null) { $0.union($1.boundingBoxOfPath) }
    let fit = size * logoShare / max(bounds.width, bounds.height)
    var transform = CGAffineTransform(translationX: size / 2, y: size / 2)
        .scaledBy(x: fit, y: fit)
        .translatedBy(x: -bounds.midX, y: -bounds.midY)
    let placed = outlines.map { $0.copy(using: &transform)! }

    // Cut the logo out of the square.
    context.setBlendMode(.clear)
    placed.forEach(context.addPath)
    context.fillPath()

    // Widen the cuts: trace the lower two strokes (the SVG lists the top one first) in the
    // square's colour, which thins them and opens the hairline cut above each.
    context.setBlendMode(.normal)
    context.setStrokeColor(black)
    context.setLineWidth(cutWidth * CGFloat(scale))
    context.setLineJoin(.round)
    for stroke in placed.dropFirst() {
        context.addPath(stroke)
        context.strokePath()
    }
    // Set only now: a point size on the bitmap would scale the drawing above for 2x.
    rep.size = NSSize(width: points, height: points)
    return rep
}

let svg = try! String(contentsOfFile: arguments[1], encoding: .utf8)
let outlines = logoOutlines(svg: svg)
guard outlines.count == 3 else { fatalError("expected the logo's three strokes, found \(outlines.count)") }
let reps = [1, 2].map { drawIcon(outlines, scale: $0) }
guard let tiff = NSBitmapImageRep.tiffRepresentationOfImageReps(in: reps, using: .lzw, factor: 0) else {
    fatalError("could not encode \(arguments[2])")
}
try! tiff.write(to: URL(fileURLWithPath: arguments[2]))
