// Takes pictures out of a video: swift tools/frames.swift video.mp4 folder 0.0 0.5 1.0 ...
import AVFoundation
import ImageIO
import UniformTypeIdentifiers

let (input, output, times) = (CommandLine.arguments[1], CommandLine.arguments[2], CommandLine.arguments[3...].map { Double($0)! })
let done = DispatchSemaphore(value: 0)
Task {
    do {
        let asset = AVURLAsset(url: URL(fileURLWithPath: input)), last = try await asset.load(.duration).seconds - 0.05
        let pictures = AVAssetImageGenerator(asset: asset)
        pictures.requestedTimeToleranceBefore = .zero
        pictures.requestedTimeToleranceAfter = .zero
        for (i, time) in times.enumerated() {
            let (image, _) = try await pictures.image(at: CMTime(seconds: min(time, last), preferredTimescale: 60000))
            let url = URL(fileURLWithPath: "\(output)/\(String(format: "%03d", i)).png")
            let file = CGImageDestinationCreateWithURL(url as CFURL, UTType.png.identifier as CFString, 1, nil)!
            CGImageDestinationAddImage(file, image, nil)
            CGImageDestinationFinalize(file)
        }
    } catch { print(error); exit(1) }
    done.signal()
}
done.wait()
