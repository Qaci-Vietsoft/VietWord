# Makes the files the import tests open: two reports, each as an old .doc (Word 97-2003) and as
# a .pdf, all written by Microsoft Word through its COM interface, with content of our own.
#
#   powershell -ExecutionPolicy Bypass -File tools\interop\make-import-fixtures.ps1
#
# Needs Microsoft Word on Windows. Files go to crates\vw-import\tests\fixtures. Word is told to
# leave personal information out, and its user name is put back after.

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$out = Join-Path $root 'crates\vw-import\tests\fixtures'
New-Item -ItemType Directory -Force $out | Out-Null

$word = New-Object -ComObject Word.Application
$word.Visible = $false
$word.DisplayAlerts = 0
$oldName = $word.UserName
$oldInitials = $word.UserInitials
$oldLocal = $word.Options.UseLocalUserInfo
$word.Options.UseLocalUserInfo = $true
$word.UserName = 'VietSoft QA'
$word.UserInitials = 'QA'

function Para($sel, [string]$text, $style) {
    if ($null -ne $style) { $sel.Style = [int]$style }
    $sel.TypeText($text)
    $sel.TypeParagraph()
}

try {
    $doc = $word.Documents.Add()
    $sel = $word.Selection
    $word.Options.AutoFormatAsYouTypeReplaceHyperlinks = $false
    $ps = $doc.PageSetup
    $ps.PaperSize = 7
    $ps.TopMargin = $word.CentimetersToPoints(2); $ps.BottomMargin = $word.CentimetersToPoints(2)
    $ps.LeftMargin = $word.CentimetersToPoints(3); $ps.RightMargin = $word.CentimetersToPoints(2)
    $normal = $doc.Styles.Item(-1)
    $normal.Font.Name = 'Times New Roman'; $normal.Font.Size = 13

    Para $sel 'Báo cáo thư viện số' -63
    Para $sel 'Chương 1. Đặt vấn đề' -2
    $sel.Style = -1
    $sel.TypeText('Sinh viên tra cứu tài liệu ở ')
    $sel.Font.Bold = 1; $sel.TypeText('mọi nơi'); $sel.Font.Bold = 0
    $sel.TypeText(', đặt trước sách và ')
    $sel.Font.Italic = 1; $sel.TypeText('nhận thông báo'); $sel.Font.Italic = 0
    $sel.TypeText(' khi sách được trả. Hệ thống ghi lại lượt mượn theo từng khoa để nhà trường lập kế hoạch mua sách cho năm học sau.')
    $sel.TypeParagraph()
    # The same words in combining marks (NFD), as pasted from elsewhere.
    Para $sel ('Phương pháp nghiên cứu'.Normalize([Text.NormalizationForm]::FormD)) -1
    $sel.ParagraphFormat.Alignment = 1
    $sel.Font.Size = 16
    $sel.TypeText('Kết quả khảo sát')
    $sel.TypeParagraph()
    $sel.Font.Size = 13
    $sel.ParagraphFormat.Alignment = 0

    $t = $doc.Tables.Add($sel.Range, 3, 3)
    $t.Borders.Enable = 1
    $cells = @(
        @('Họ và tên', 'Khoa', 'Số lượt mượn'),
        @('Trần Thị Hằng', 'Công nghệ thông tin', '12'),
        @('Lê Văn Đức', 'Quản trị kinh doanh', '7'))
    for ($r = 0; $r -lt 3; $r++) {
        for ($c = 0; $c -lt 3; $c++) { $t.Cell($r + 1, $c + 1).Range.Text = $cells[$r][$c] }
    }
    $sel.EndKey(6) | Out-Null
    $sel.TypeParagraph()
    Para $sel '1.1. Phạm vi' -3
    Para $sel 'Chỉ khảo sát sinh viên năm nhất.' -1
    $sel.InsertBreak(7)
    Para $sel 'Chương 2. Kết luận' -2
    Para $sel 'Thư viện số được dùng nhiều hơn vào kỳ thi.' -1
    $sel.TypeText('Xem thêm tại trang của trường.')

    $doc.RemovePersonalInformation = $true
    [string]$path = Join-Path $out 'bao-cao.pdf'
    $doc.SaveAs2($path, 17)
    [string]$path = Join-Path $out 'bao-cao.doc'
    $doc.SaveAs2($path, 0)
    $doc.Close([ref]0)
    # A second report with what real ones have: a picture, a merged cell, a footnote, lists, a
    # link, a header, page numbers, justified text with an indented first line.
    $doc = $word.Documents.Add()
    $sel = $word.Selection
    $ps = $doc.PageSetup
    $ps.PaperSize = 7
    $ps.TopMargin = $word.CentimetersToPoints(2.5); $ps.BottomMargin = $word.CentimetersToPoints(2.5)
    $ps.LeftMargin = $word.CentimetersToPoints(3); $ps.RightMargin = $word.CentimetersToPoints(2)
    $normal = $doc.Styles.Item(-1)
    $normal.Font.Name = 'Times New Roman'; $normal.Font.Size = 13
    $normal.ParagraphFormat.SpaceAfter = 6; $normal.ParagraphFormat.LineSpacingRule = 0
    $doc.Sections.Item(1).Headers.Item(1).Range.Text = 'Đề cương khảo sát thư viện'
    $doc.Sections.Item(1).Footers.Item(1).PageNumbers.Add(1) | Out-Null

    Para $sel 'Đề cương khảo sát' -63
    $sel.Style = -1
    $long = 'Khảo sát tìm hiểu cách sinh viên dùng thư viện số trong học kỳ này, những khó khăn khi tìm tài liệu và mong muốn của các bạn với dịch vụ mượn sách từ xa. Kết quả giúp thư viện chọn việc cần làm trước.'
    $sel.ParagraphFormat.Alignment = 3
    $sel.ParagraphFormat.FirstLineIndent = $word.CentimetersToPoints(1)
    for ($n = 1; $n -le 12; $n++) { $sel.TypeText("Mục $n. $long"); $sel.TypeParagraph() }
    $sel.ParagraphFormat.FirstLineIndent = 0
    $sel.ParagraphFormat.Alignment = 0
    $sel.TypeText('Số liệu lấy từ phòng Đào tạo')
    $doc.Footnotes.Add($sel.Range, [Type]::Missing, 'Báo cáo năm học vừa qua.') | Out-Null
    # The mark goes after the insertion point; step over it.
    $sel.MoveRight(1, 1) | Out-Null
    $sel.TypeText(' và từ thư viện.')
    $sel.TypeParagraph()
    $sel.Range.ListFormat.ApplyBulletDefault()
    $sel.TypeText('Phiếu hỏi trên giấy'); $sel.TypeParagraph()
    $sel.TypeText('Phiếu hỏi trực tuyến'); $sel.TypeParagraph()
    $sel.Range.ListFormat.RemoveNumbers()
    $sel.Range.ListFormat.ApplyNumberDefault()
    $sel.TypeText('Gửi phiếu'); $sel.TypeParagraph()
    $sel.TypeText('Tổng hợp'); $sel.TypeParagraph()
    $sel.Range.ListFormat.RemoveNumbers()
    $sel.ParagraphFormat.LeftIndent = 0; $sel.ParagraphFormat.FirstLineIndent = 0

    Add-Type -AssemblyName System.Drawing
    $png = Join-Path ([IO.Path]::GetTempPath()) 'vw-import-anh.png'
    $bmp = New-Object System.Drawing.Bitmap 120, 60
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.Clear([System.Drawing.Color]::FromArgb(30, 90, 200))
    $g.FillRectangle([System.Drawing.Brushes]::Orange, 0, 0, 60, 60)
    $g.Dispose(); $bmp.Save($png); $bmp.Dispose()
    $pic = $sel.InlineShapes.AddPicture($png, $false, $true)
    $pic.Width = 180; $pic.Height = 90
    Remove-Item $png
    $sel.EndKey(6) | Out-Null
    $sel.TypeParagraph()
    $sel.Hyperlinks.Add($sel.Range, 'https://thuvien.example.vn/khao-sat', '', '', 'Phiếu khảo sát') | Out-Null
    $sel.EndKey(6) | Out-Null
    $sel.TypeParagraph()

    $t = $doc.Tables.Add($sel.Range, 2, 3)
    $t.Borders.Enable = 1
    $t.Cell(1, 1).Merge($t.Cell(1, 2))
    $t.Cell(1, 1).Range.Text = 'Khoa và ngành'
    $t.Cell(1, 2).Range.Text = 'Số phiếu'
    $t.Cell(2, 1).Range.Text = 'Kỹ thuật'
    $t.Cell(2, 2).Range.Text = 'Phần mềm'
    $t.Cell(2, 3).Range.Text = '40'
    $sel.EndKey(6) | Out-Null
    $sel.TypeText('Hết.')

    $doc.RemovePersonalInformation = $true
    [string]$path = Join-Path $out 'de-cuong.pdf'
    $doc.SaveAs2($path, 17)
    [string]$path = Join-Path $out 'de-cuong.doc'
    $doc.SaveAs2($path, 0)
    $doc.Close([ref]0)
    Write-Output 'Da tao bao-cao va de-cuong (.doc, .pdf)'
}
finally {
    $word.UserName = $oldName
    $word.UserInitials = $oldInitials
    $word.Options.UseLocalUserInfo = $oldLocal
    $word.Quit([ref]0)
}
