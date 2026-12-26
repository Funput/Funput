import UIKit

/// Reads back what a label really painted, so a test does not trust its own layout maths.
@MainActor
enum MarkInk {
    /// The box around the painted pixels, in the label's coordinates; nil if it drew nothing.
    static func drawnBounds(of label: UILabel) -> CGRect? {
        let scale = 4
        let width = Int(label.bounds.width) * scale
        let height = Int(label.bounds.height) * scale
        var alpha = [UInt8](repeating: 0, count: width * height)
        let drew = alpha.withUnsafeMutableBytes { buffer -> Bool in
            guard let context = CGContext(
                data: buffer.baseAddress, width: width, height: height,
                bitsPerComponent: 8, bytesPerRow: width, space: CGColorSpaceCreateDeviceGray(),
                bitmapInfo: CGImageAlphaInfo.alphaOnly.rawValue
            ) else { return false }
            // UIKit draws with y pointing down.
            context.translateBy(x: 0, y: CGFloat(height))
            context.scaleBy(x: CGFloat(scale), y: -CGFloat(scale))
            UIGraphicsPushContext(context)
            defer { UIGraphicsPopContext() }
            label.drawText(in: label.bounds)
            return true
        }
        let painted = alpha.indices.filter { alpha[$0] > 96 }
        guard drew, !painted.isEmpty else { return nil }
        let columns = painted.map { $0 % width }
        let rows = painted.map { $0 / width }
        let unit = 1 / CGFloat(scale)
        return CGRect(
            x: CGFloat(columns.min()!) * unit,
            y: CGFloat(rows.min()!) * unit,
            width: CGFloat(columns.max()! - columns.min()! + 1) * unit,
            height: CGFloat(rows.max()! - rows.min()! + 1) * unit
        )
    }
}
