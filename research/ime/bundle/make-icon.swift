import Foundation
import CoreGraphics
import ImageIO
import UniformTypeIdentifiers

// Original geometric sun TIFF icon, accepted by SDK TextServices.h. No
// external assets or GUI initialization.
let target = URL(fileURLWithPath: CommandLine.arguments[1])
let size = 32
let ctx = CGContext(data:nil,width:size,height:size,bitsPerComponent:8,bytesPerRow:size*4,space:CGColorSpaceCreateDeviceRGB(),bitmapInfo:CGImageAlphaInfo.premultipliedLast.rawValue)!
let n = CGFloat(size), center = CGPoint(x:n/2,y:n/2)
ctx.setFillColor(red:0.10,green:0.16,blue:0.25,alpha:1)
ctx.fillEllipse(in:CGRect(x:n*0.02,y:n*0.02,width:n*0.96,height:n*0.96))
ctx.setFillColor(red:1,green:0.76,blue:0.20,alpha:1)
ctx.fillEllipse(in:CGRect(x:n*0.30,y:n*0.30,width:n*0.40,height:n*0.40))
ctx.setStrokeColor(red:1,green:0.76,blue:0.20,alpha:1); ctx.setLineWidth(max(1,n*0.055)); ctx.setLineCap(.round)
for i in 0..<8 {
    let a=CGFloat(i)*(.pi/4), start=n*0.29, end=n*0.39
    ctx.move(to:CGPoint(x:center.x+cos(a)*start,y:center.y+sin(a)*start)); ctx.addLine(to:CGPoint(x:center.x+cos(a)*end,y:center.y+sin(a)*end)); ctx.strokePath()
}
let dest=CGImageDestinationCreateWithURL(target as CFURL,UTType.tiff.identifier as CFString,1,nil)!
CGImageDestinationAddImage(dest,ctx.makeImage()!,nil)
guard CGImageDestinationFinalize(dest) else { exit(1) }
