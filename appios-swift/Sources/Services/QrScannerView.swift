import AVFoundation
import SwiftUI
import UIKit

/// Full LAN Sync sheet providing live QR scanning and a manual `"Dán mã ghép nối"` fallback tab.
struct LanSyncSheet: View {
    let isSyncing: Bool
    let statusMessage: String?
    var pendingConfirmation: SyncQrParams? = nil
    var onConfirmPending: (() -> Void)? = nil
    var onCancelPending: (() -> Void)? = nil
    let onScannedUri: (String) -> Void
    let onDismiss: () -> Void

    @State private var selectedTab: Int = 0
    @State private var manualUri: String = ""
    @State private var validationHint: String?
    @Environment(\.colorScheme) private var colorScheme

    var body: some View {
        let palette = KotoPalette.forScheme(colorScheme)
        NavigationStack {
            VStack(spacing: 16) {
                if let pending = pendingConfirmation {
                    pendingConfirmationView(params: pending, palette: palette)
                } else {
                    Picker("Chế độ ghép nối", selection: $selectedTab) {
                        Text("Quét mã QR").tag(0)
                        Text("Dán mã ghép nối").tag(1)
                    }
                    .pickerStyle(.segmented)
                    .padding(.horizontal, 16)

                    if selectedTab == 0 {
                        cameraTabView(palette: palette)
                    } else {
                        manualTabView(palette: palette)
                    }
                }

                if let status = statusMessage, !status.isEmpty {
                    HStack(spacing: 10) {
                        if isSyncing {
                            ProgressView()
                                .tint(palette.primary)
                        }
                        Text(status)
                            .font(.footnote.weight(.medium))
                            .foregroundStyle(palette.textPrimary)
                            .frame(maxWidth: .infinity, alignment: .leading)
                    }
                    .padding(12)
                    .background(palette.primaryContainer, in: RoundedRectangle(cornerRadius: 12))
                    .padding(.horizontal, 16)
                }

                Spacer(minLength: 8)
            }
            .padding(.top, 12)
            .background(palette.background.ignoresSafeArea())
            .navigationTitle("Đồng bộ với máy tính")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button("Đóng") { onDismiss() }
                }
            }
        }
    }

    @ViewBuilder
    private func pendingConfirmationView(params: SyncQrParams, palette: KotoPalette) -> some View {
        VStack(alignment: .leading, spacing: 14) {
            HStack(spacing: 10) {
                Image(systemName: "shield.checkered")
                    .font(.title2)
                    .foregroundStyle(palette.primary)
                Text("Xác nhận đồng bộ với máy tính")
                    .font(.headline)
                    .foregroundStyle(palette.textPrimary)
            }

            Text("Ứng dụng được mở từ liên kết kotojp://sync. Kiểm tra thông tin thiết bị bên dưới trước khi gửi và gộp bản sao lưu tiến độ học:")
                .font(.footnote)
                .foregroundStyle(palette.textSecondary)

            VStack(alignment: .leading, spacing: 6) {
                if !params.host.isEmpty {
                    Text("Tên máy: \(params.host)")
                        .font(.subheadline.weight(.semibold))
                        .foregroundStyle(palette.textPrimary)
                }
                Text("Địa chỉ IP: \(params.ips.joined(separator: ", "))")
                    .font(.caption.monospaced())
                    .foregroundStyle(palette.textPrimary)
                Text("Cổng: \(params.port)")
                    .font(.caption.monospaced())
                    .foregroundStyle(palette.textPrimary)
                Text("Mã PIN: \(params.pin)")
                    .font(.caption.monospaced())
                    .foregroundStyle(palette.textSecondary)
            }
            .frame(maxWidth: .infinity, alignment: .leading)
            .padding(12)
            .background(palette.background, in: RoundedRectangle(cornerRadius: 12))

            HStack(spacing: 10) {
                Button("Hủy") {
                    onCancelPending?()
                }
                .buttonStyle(.bordered)
                .frame(maxWidth: .infinity)

                Button("Xác nhận đồng bộ") {
                    onConfirmPending?()
                }
                .buttonStyle(.borderedProminent)
                .frame(maxWidth: .infinity)
                .disabled(isSyncing)
            }
        }
        .padding(16)
        .background(palette.surface, in: RoundedRectangle(cornerRadius: 16))
        .overlay(
            RoundedRectangle(cornerRadius: 16)
                .stroke(palette.primary.opacity(0.4), lineWidth: 1.5)
        )
        .padding(.horizontal, 16)
    }

    @ViewBuilder
    private func cameraTabView(palette: KotoPalette) -> some View {
        VStack(spacing: 12) {
            QrScannerRepresentable(isActive: !isSyncing && selectedTab == 0 && pendingConfirmation == nil) { code in
                if LanSyncClient.parseQrUri(code) != nil {
                    validationHint = nil
                    onScannedUri(code)
                } else {
                    validationHint = "Mã QR này không phải mã ghép nối của KotoJP."
                }
            }
            .frame(maxWidth: .infinity)
            .frame(height: 300)
            .clipShape(RoundedRectangle(cornerRadius: 18))
            .overlay(
                RoundedRectangle(cornerRadius: 18)
                    .stroke(palette.primary.opacity(0.6), lineWidth: 2)
            )
            .padding(.horizontal, 16)

            if let hint = validationHint {
                Text(hint)
                    .font(.caption.weight(.medium))
                    .foregroundStyle(palette.accent)
                    .padding(.horizontal, 16)
            }

            VStack(alignment: .leading, spacing: 6) {
                Text("Hướng dẫn nhanh:")
                    .font(.subheadline.weight(.semibold))
                    .foregroundStyle(palette.textPrimary)
                Text("1. Đảm bảo iPhone và máy tính đang dùng chung mạng Wi-Fi.")
                Text("2. Trên máy tính, mở KotoJP → Thống kê → Đồng bộ qua Wi-Fi.")
                Text("3. Đưa máy ảnh quét mã QR hiển thị trên màn hình máy tính.")
            }
            .font(.caption)
            .foregroundStyle(palette.textMuted)
            .frame(maxWidth: .infinity, alignment: .leading)
            .padding(14)
            .background(palette.surface, in: RoundedRectangle(cornerRadius: 14))
            .padding(.horizontal, 16)
        }
    }

    @ViewBuilder
    private func manualTabView(palette: KotoPalette) -> some View {
        VStack(alignment: .leading, spacing: 12) {
            Text("Dán mã ghép nối từ máy tính")
                .font(.subheadline.weight(.semibold))
                .foregroundStyle(palette.textPrimary)

            TextEditor(text: $manualUri)
                .font(.system(.footnote, design: .monospaced))
                .frame(height: 110)
                .padding(10)
                .background(palette.surface, in: RoundedRectangle(cornerRadius: 12))
                .overlay(
                    RoundedRectangle(cornerRadius: 12)
                        .stroke(palette.border, lineWidth: 1)
                )

            HStack(spacing: 10) {
                Button {
                    if let pasted = UIPasteboard.general.string {
                        manualUri = pasted.trimmingCharacters(in: .whitespacesAndNewlines)
                        validationHint = nil
                    }
                } label: {
                    Label("Dán từ bộ nhớ tạm", systemImage: "doc.on.clipboard")
                        .font(.subheadline.weight(.medium))
                        .frame(maxWidth: .infinity)
                        .padding(.vertical, 10)
                }
                .buttonStyle(.bordered)

                Button {
                    let clean = manualUri.trimmingCharacters(in: .whitespacesAndNewlines)
                    if LanSyncClient.parseQrUri(clean) != nil {
                        validationHint = nil
                        onScannedUri(clean)
                    } else {
                        validationHint = "Mã ghép nối chưa đúng định dạng. Hãy sao chép lại từ KotoJP trên máy tính."
                    }
                } label: {
                    Label("Đồng bộ ngay", systemImage: "arrow.triangle.2.circlepath")
                        .font(.subheadline.weight(.semibold))
                        .frame(maxWidth: .infinity)
                        .padding(.vertical, 10)
                }
                .buttonStyle(.borderedProminent)
                .disabled(isSyncing || manualUri.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty)
            }

            if let hint = validationHint {
                Text(hint)
                    .font(.caption.weight(.medium))
                    .foregroundStyle(palette.accent)
            }
        }
        .padding(.horizontal, 16)
    }
}

/// `UIViewControllerRepresentable` wrapper around `AVCaptureSession` with strict lifecycle cleanup.
struct QrScannerRepresentable: UIViewControllerRepresentable {
    let isActive: Bool
    let onDetect: (String) -> Void

    func makeUIViewController(context: Context) -> QrScannerViewController {
        let vc = QrScannerViewController()
        vc.onDetect = onDetect
        return vc
    }

    func updateUIViewController(_ uiViewController: QrScannerViewController, context: Context) {
        uiViewController.onDetect = onDetect
        uiViewController.setScanningActive(isActive)
    }

    static func dismantleUIViewController(_ uiViewController: QrScannerViewController, coordinator: ()) {
        uiViewController.teardownSession()
    }
}

final class QrScannerViewController: UIViewController, AVCaptureMetadataOutputObjectsDelegate {
    var onDetect: ((String) -> Void)?

    private let sessionQueue = DispatchQueue(label: "vn.kotojp.qr.session")
    private let captureSession = AVCaptureSession()
    private let stateLock = NSLock()
    private var previewLayer: AVCaptureVideoPreviewLayer?
    private var _isConfigured = false
    private var _isScanningActive = true
    private var _isTornDown = false

    private var isConfigured: Bool {
        get {
            stateLock.lock()
            defer { stateLock.unlock() }
            return _isConfigured
        }
        set {
            stateLock.lock()
            _isConfigured = newValue
            stateLock.unlock()
        }
    }

    private var isScanningActive: Bool {
        get {
            stateLock.lock()
            defer { stateLock.unlock() }
            return _isScanningActive
        }
        set {
            stateLock.lock()
            _isScanningActive = newValue
            stateLock.unlock()
        }
    }

    private var isTornDown: Bool {
        get {
            stateLock.lock()
            defer { stateLock.unlock() }
            return _isTornDown
        }
        set {
            stateLock.lock()
            _isTornDown = newValue
            stateLock.unlock()
        }
    }
    private var lastEmittedCode: String?
    private var lastEmitTime: Date = .distantPast

    private let statusLabel: UILabel = {
        let label = UILabel()
        label.textColor = .white
        label.font = .preferredFont(forTextStyle: .footnote)
        label.textAlignment = .center
        label.numberOfLines = 0
        label.translatesAutoresizingMaskIntoConstraints = false
        return label
    }()

    override func viewDidLoad() {
        super.viewDidLoad()
        view.backgroundColor = .black
        view.addSubview(statusLabel)
        NSLayoutConstraint.activate([
            statusLabel.leadingAnchor.constraint(equalTo: view.leadingAnchor, constant: 20),
            statusLabel.trailingAnchor.constraint(equalTo: view.trailingAnchor, constant: -20),
            statusLabel.centerYAnchor.constraint(equalTo: view.centerYAnchor)
        ])
        checkPermissionAndConfigure()
    }

    override func viewDidLayoutSubviews() {
        super.viewDidLayoutSubviews()
        previewLayer?.frame = view.bounds
    }

    override func viewWillAppear(_ animated: Bool) {
        super.viewWillAppear(animated)
        guard !isTornDown else { return }
        setScanningActive(isScanningActive)
    }

    override func viewWillDisappear(_ animated: Bool) {
        super.viewWillDisappear(animated)
        stopRunning()
    }

    func setScanningActive(_ active: Bool) {
        guard !isTornDown else { return }
        isScanningActive = active
        if active {
            startRunningIfReady()
        } else {
            stopRunning()
        }
    }

    func teardownSession() {
        isTornDown = true
        isScanningActive = false
        onDetect = nil
        let removePreview = { [weak self] in
            self?.previewLayer?.removeFromSuperlayer()
            self?.previewLayer = nil
        }
        if Thread.isMainThread {
            removePreview()
        } else {
            DispatchQueue.main.async(execute: removePreview)
        }
        let session = captureSession
        sessionQueue.async { [weak self] in
            if session.isRunning {
                session.stopRunning()
            }
            session.inputs.forEach { session.removeInput($0) }
            session.outputs.forEach { session.removeOutput($0) }
            self?.isConfigured = false
        }
    }

    private func checkPermissionAndConfigure() {
        switch AVCaptureDevice.authorizationStatus(for: .video) {
        case .authorized:
            configureSession()
        case .notDetermined:
            statusLabel.text = "Đang xin quyền máy ảnh..."
            AVCaptureDevice.requestAccess(for: .video) { [weak self] granted in
                DispatchQueue.main.async {
                    guard let self = self, !self.isTornDown else { return }
                    if granted {
                        self.configureSession()
                    } else {
                        self.statusLabel.text = "Chưa có quyền máy ảnh.\nHãy bật quyền Máy ảnh trong Cài đặt hoặc dùng mục \"Dán mã ghép nối\"."
                    }
                }
            }
        case .denied, .restricted:
            statusLabel.text = "Chưa có quyền máy ảnh.\nHãy bật quyền Máy ảnh trong Cài đặt hoặc dùng mục \"Dán mã ghép nối\"."
        @unknown default:
            statusLabel.text = "Không thể truy cập máy ảnh trên thiết bị này."
        }
    }

    private func configureSession() {
        sessionQueue.async { [weak self] in
            guard let self = self, !self.isConfigured, !self.isTornDown else { return }
            guard let videoDevice = AVCaptureDevice.default(for: .video),
                  let videoInput = try? AVCaptureDeviceInput(device: videoDevice),
                  self.captureSession.canAddInput(videoInput) else {
                DispatchQueue.main.async { [weak self] in
                    guard let self = self, !self.isTornDown else { return }
                    self.statusLabel.text = "Thiết bị không có máy ảnh khả dụng.\nBạn có thể chuyển sang mục \"Dán mã ghép nối\"."
                }
                return
            }

            self.captureSession.beginConfiguration()
            self.captureSession.addInput(videoInput)

            let metadataOutput = AVCaptureMetadataOutput()
            if self.captureSession.canAddOutput(metadataOutput) {
                self.captureSession.addOutput(metadataOutput)
                metadataOutput.setMetadataObjectsDelegate(self, queue: DispatchQueue.main)
                if metadataOutput.availableMetadataObjectTypes.contains(.qr) {
                    metadataOutput.metadataObjectTypes = [.qr]
                }
            }
            self.captureSession.commitConfiguration()
            self.isConfigured = true

            DispatchQueue.main.async { [weak self] in
                guard let self = self, !self.isTornDown else { return }
                let preview = AVCaptureVideoPreviewLayer(session: self.captureSession)
                preview.videoGravity = .resizeAspectFill
                preview.frame = self.view.bounds
                self.view.layer.insertSublayer(preview, at: 0)
                self.previewLayer = preview
                self.statusLabel.text = nil
                self.startRunningIfReady()
            }
        }
    }

    private func startRunningIfReady() {
        sessionQueue.async { [weak self] in
            guard let self = self,
                  self.isConfigured,
                  !self.isTornDown,
                  self.isScanningActive,
                  !self.captureSession.isRunning else { return }
            self.captureSession.startRunning()
        }
    }

    private func stopRunning() {
        sessionQueue.async { [weak self] in
            guard let self = self, self.captureSession.isRunning else { return }
            self.captureSession.stopRunning()
        }
    }

    func metadataOutput(
        _ output: AVCaptureMetadataOutput,
        didOutput metadataObjects: [AVMetadataObject],
        from connection: AVCaptureConnection
    ) {
        guard !isTornDown,
              isScanningActive,
              let readable = metadataObjects.first as? AVMetadataMachineReadableCodeObject,
              readable.type == .qr,
              let value = readable.stringValue,
              !value.isEmpty else {
            return
        }

        let now = Date()
        if value == lastEmittedCode && now.timeIntervalSince(lastEmitTime) < 2.5 {
            return
        }
        lastEmittedCode = value
        lastEmitTime = now

        let generator = UINotificationFeedbackGenerator()
        generator.notificationOccurred(.success)
        onDetect?(value)
    }
}
