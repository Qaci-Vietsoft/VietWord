# Makes the Word side of the interop corpus: real .docx files written by Microsoft Word
# through its COM interface, with content of our own (no real student data).
#
#   powershell -ExecutionPolicy Bypass -File tools\interop\make-word-fixtures.ps1
#
# Needs Microsoft Word on Windows. Files go to crates\vw-docx\tests\fixtures\interop\word.
# Word's user name is set to "VietSoft QA" (and "use these values regardless of sign-in" is
# switched on) while the files are written, and both are put back after, so no personal name
# ends up in the files. Check with tools\interop\check-personal.py before committing.

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$out = Join-Path $root 'crates\vw-docx\tests\fixtures\interop\word'
New-Item -ItemType Directory -Force $out | Out-Null
$tmp = Join-Path ([IO.Path]::GetTempPath()) ('vw-interop-' + [guid]::NewGuid())
New-Item -ItemType Directory -Force $tmp | Out-Null

Add-Type -AssemblyName System.Drawing

function New-Diagram([string]$path, [int]$w, [int]$h, [string]$label, [string]$color) {
    $bmp = New-Object System.Drawing.Bitmap $w, $h
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.SmoothingMode = 'AntiAlias'
    $g.Clear([System.Drawing.Color]::White)
    $pen = New-Object System.Drawing.Pen ([System.Drawing.ColorTranslator]::FromHtml($color)), 4
    $brush = New-Object System.Drawing.SolidBrush ([System.Drawing.ColorTranslator]::FromHtml($color))
    $g.DrawRectangle($pen, 10, 10, $w - 20, $h - 20)
    $g.FillEllipse($brush, [int]($w / 2 - 40), [int]($h / 2 - 60), 80, 80)
    $font = New-Object System.Drawing.Font 'Arial', 20
    $g.DrawString($label, $font, [System.Drawing.Brushes]::Black, 24, $h - 60)
    $g.Dispose()
    $bmp.Save($path, [System.Drawing.Imaging.ImageFormat]::Png)
    $bmp.Dispose()
}

$pic1 = Join-Path $tmp 'so-do.png'
$pic2 = Join-Path $tmp 'logo.png'
New-Diagram $pic1 640 360 'So do he thong' '#1F6FEB'
New-Diagram $pic2 300 300 'Logo' '#D9480F'

$word = New-Object -ComObject Word.Application
$word.Visible = $false
$word.DisplayAlerts = 0
$oldName = $word.UserName
$oldInitials = $word.UserInitials
$oldLocal = $word.Options.UseLocalUserInfo
# Without this, Word writes the name of the signed-in Office account instead.
$word.Options.UseLocalUserInfo = $true
$word.UserName = 'VietSoft QA'
$word.UserInitials = 'QA'

function Save-Doc($doc, [string]$name) {
    [string]$path = Join-Path $out $name
    $doc.SaveAs2($path, 16)
    $doc.Close([ref]0)
    Write-Output "Đã tạo $name"
}

function Para($sel, [string]$text, $style) {
    if ($null -ne $style) { $sel.Style = [int]$style }
    $sel.TypeText($text)
    $sel.TypeParagraph()
}

try {
    # 1. A student report: headings, a table of contents, lists, a table with merged cells, a
    #    picture with a caption, a footnote, a link, a comment, page numbers.
    $doc = $word.Documents.Add()
    $sel = $word.Selection
    $ps = $doc.PageSetup
    $ps.TopMargin = $word.CentimetersToPoints(2); $ps.BottomMargin = $word.CentimetersToPoints(2)
    $ps.LeftMargin = $word.CentimetersToPoints(3); $ps.RightMargin = $word.CentimetersToPoints(2)
    $normal = $doc.Styles.Item(-1)
    $normal.Font.Name = 'Times New Roman'; $normal.Font.Size = 13
    $normal.ParagraphFormat.LineSpacingRule = 1
    Para $sel 'BÁO CÁO ĐỒ ÁN TỐT NGHIỆP' -63
    Para $sel 'Mục lục' -1
    $tocAt = $sel.Range
    $sel.TypeParagraph()
    $sel.InsertBreak(7)
    Para $sel 'Chương 1. Tổng quan đề tài' -2
    Para $sel '1.1. Lý do chọn đề tài' -3
    $sel.Style = [int]-1
    $sel.ParagraphFormat.Alignment = 3
    $sel.TypeText('Thư viện trường hiện quản lý hơn mười nghìn đầu sách bằng sổ ghi tay. ')
    $sel.Font.Bold = 1; $sel.TypeText('Việc mượn trả chậm'); $sel.Font.Bold = 0
    $sel.TypeText(' và ')
    $sel.Font.Italic = 1; $sel.TypeText('khó thống kê'); $sel.Font.Italic = 0
    $sel.TypeText(' khiến sinh viên phải chờ lâu. Nhóm đề xuất xây dựng ')
    $sel.Font.Underline = 1; $sel.TypeText('ứng dụng quản lý thư viện'); $sel.Font.Underline = 0
    $sel.TypeText(' trên điện thoại.')
    $doc.Footnotes.Add($sel.Range, [Type]::Missing, 'Số liệu khảo sát tháng 9 năm 2026 tại cơ sở Hòa Lạc.') | Out-Null
    $sel.TypeParagraph()
    $sel.TypeText('Màu chữ đỏ: ')
    $sel.Font.Color = 255; $sel.TypeText('lưu ý quan trọng'); $sel.Font.Color = -16777216
    $sel.TypeText(', tô sáng: ')
    $sel.Range.HighlightColorIndex = 7
    $sel.TypeText('cần kiểm tra')
    $sel.Range.HighlightColorIndex = 0
    $sel.TypeText('. Xem thêm tại ')
    $doc.Hyperlinks.Add($sel.Range, 'https://example.edu.vn/thu-vien', [Type]::Missing, [Type]::Missing, 'trang thư viện') | Out-Null
    $sel.TypeText('.')
    $sel.TypeParagraph()
    Para $sel '1.2. Mục tiêu' -3
    $sel.Style = [int]-1
    $sel.Range.ListFormat.ApplyBulletDefault()
    $sel.TypeText('Quản lý đầu sách và độc giả'); $sel.TypeParagraph()
    $sel.TypeText('Mượn, trả và gia hạn trên điện thoại'); $sel.TypeParagraph()
    $sel.TypeText('Thống kê theo tháng'); $sel.TypeParagraph()
    $sel.Range.ListFormat.RemoveNumbers()
    Para $sel 'Các bước thực hiện:' -1
    $sel.Range.ListFormat.ApplyNumberDefault()
    $sel.TypeText('Khảo sát nhu cầu'); $sel.TypeParagraph()
    $sel.TypeText('Thiết kế cơ sở dữ liệu'); $sel.TypeParagraph()
    $sel.TypeText('Lập trình và kiểm thử'); $sel.TypeParagraph()
    $sel.Range.ListFormat.RemoveNumbers()
    Para $sel 'Chương 2. Phân tích và thiết kế' -2
    Para $sel '2.1. Dữ liệu' -3
    $sel.Style = [int]-1
    $sel.TypeText('Bảng 1 liệt kê các bảng dữ liệu chính.')
    $sel.TypeParagraph()
    $t = $doc.Tables.Add($sel.Range, 4, 3)
    $t.Borders.Enable = 1
    $cells = @(
        @('STT', 'Bảng', 'Mô tả'),
        @('1', 'Sách', 'Mã sách, tên sách, tác giả'),
        @('2', 'Độc giả', 'Mã sinh viên, họ tên, lớp'),
        @('3', 'Phiếu mượn', 'Ngày mượn, hạn trả')
    )
    for ($r = 1; $r -le 4; $r++) { for ($c = 1; $c -le 3; $c++) { $t.Cell($r, $c).Range.Text = $cells[$r - 1][$c - 1] } }
    $t.Rows.Item(1).Range.Font.Bold = 1
    $t.Cell(4, 2).Merge($t.Cell(4, 3))
    $t.Cell(4, 2).Range.Text = 'Phiếu mượn: ngày mượn, hạn trả (ô gộp)'
    $sel.EndKey(6) | Out-Null
    $sel.TypeParagraph()
    $sel.ParagraphFormat.Alignment = 1
    $doc.InlineShapes.AddPicture($pic1, $false, $true, $sel.Range) | Out-Null
    $sel.EndKey(6) | Out-Null
    $sel.TypeParagraph()
    $sel.InsertCaption('Figure', '. Sơ đồ hệ thống quản lý thư viện') | Out-Null
    $sel.TypeParagraph()
    $sel.Style = [int]-1
    $sel.ParagraphFormat.Alignment = 3
    $sel.TypeText('Hệ thống gồm ba phân hệ: quản lý sách, quản lý độc giả và thống kê.')
    $start = $sel.Range.Start
    $sel.TypeParagraph()
    $r = $doc.Range($start - 30, $start - 1)
    $doc.Comments.Add($r, 'Nên thêm sơ đồ luồng dữ liệu.') | Out-Null
    $sel.EndKey(6) | Out-Null
    $doc.TablesOfContents.Add($tocAt, $true, 1, 3) | Out-Null
    $doc.Sections.Item(1).Footers.Item(1).PageNumbers.Add(1, $true) | Out-Null
    $doc.Sections.Item(1).Headers.Item(1).Range.Text = 'Trường Đại học – Khoa Công nghệ thông tin'
    $doc.TablesOfContents.Item(1).Update()
    Save-Doc $doc 'bao-cao-do-an.docx'

    # 2. An administrative letter: a borderless two-column heading table, centred lines, a
    #    floating logo with square wrap, a text box, tab stops.
    $doc = $word.Documents.Add()
    $sel = $word.Selection
    $normal = $doc.Styles.Item(-1)
    $normal.Font.Name = 'Times New Roman'; $normal.Font.Size = 13
    $t = $doc.Tables.Add($sel.Range, 2, 2)
    $t.Borders.Enable = 0
    $t.Cell(1, 1).Range.Text = 'BỘ GIÁO DỤC VÀ ĐÀO TẠO'
    $t.Cell(1, 2).Range.Text = 'CỘNG HÒA XÃ HỘI CHỦ NGHĨA VIỆT NAM'
    $t.Cell(2, 1).Range.Text = 'TRƯỜNG ĐẠI HỌC MẪU'
    $t.Cell(2, 2).Range.Text = 'Độc lập - Tự do - Hạnh phúc'
    $t.Range.ParagraphFormat.Alignment = 1
    $t.Range.Font.Bold = 1
    $sel.EndKey(6) | Out-Null
    $sel.TypeParagraph()
    $sel.ParagraphFormat.Alignment = 2
    $sel.Font.Italic = 1
    $sel.TypeText('Hà Nội, ngày 08 tháng 12 năm 2026')
    $sel.Font.Italic = 0
    $sel.TypeParagraph()
    $sel.ParagraphFormat.Alignment = 1
    $sel.Font.Bold = 1
    $sel.TypeText('THÔNG BÁO')
    $sel.TypeParagraph()
    $sel.TypeText('Về việc tổ chức bảo vệ đồ án tốt nghiệp học kỳ Thu 2026')
    $sel.Font.Bold = 0
    $sel.TypeParagraph()
    $sel.ParagraphFormat.Alignment = 3
    $sel.ParagraphFormat.FirstLineIndent = $word.CentimetersToPoints(1)
    $sel.TypeText('Nhà trường thông báo lịch bảo vệ đồ án tốt nghiệp cho sinh viên các ngành Kỹ thuật phần mềm, An toàn thông tin và Trí tuệ nhân tạo như sau. Sinh viên nộp quyển báo cáo bản cứng và bản mềm trước ngày 20 tháng 12 năm 2026 tại văn phòng khoa.')
    $sel.TypeParagraph()
    $sel.ParagraphFormat.FirstLineIndent = 0
    $sel.ParagraphFormat.TabStops.Add($word.CentimetersToPoints(8)) | Out-Null
    $sel.TypeText("Thời gian:`t08 giờ 00, ngày 25 tháng 12 năm 2026")
    $sel.TypeParagraph()
    $sel.TypeText("Địa điểm:`tPhòng 201, tòa Alpha")
    $sel.TypeParagraph()
    $logo = $doc.Shapes.AddPicture($pic2, $false, $true, 360, 300, 90, 90)
    $logo.WrapFormat.Type = 0
    $box = $doc.Shapes.AddTextbox(1, 72, 480, 220, 60)
    $box.TextFrame.TextRange.Text = 'Ghi chú: mang theo thẻ sinh viên.'
    $sel.EndKey(6) | Out-Null
    $sel.ParagraphFormat.Alignment = 0
    $sel.Font.Bold = 1
    $sel.TypeText('Nơi nhận:')
    $sel.Font.Bold = 0
    $sel.TypeParagraph()
    $sel.TypeText('- Như trên;')
    $sel.TypeParagraph()
    $sel.TypeText('- Lưu: VT, ĐT.')
    Save-Doc $doc 'cong-van-thong-bao.docx'

    # 3. A reviewed draft: tracked insertions, deletions and a format change, comments with a reply.
    $doc = $word.Documents.Add()
    $sel = $word.Selection
    Para $sel 'Nhận xét đồ án' -2
    $sel.Style = [int]-1
    $sel.TypeText('Đồ án đã hoàn thành các chức năng chính. Phần kiểm thử còn sơ sài và thiếu số liệu hiệu năng.')
    $sel.TypeParagraph()
    $sel.TypeText('Sinh viên cần bổ sung tài liệu tham khảo theo chuẩn APA.')
    $sel.TypeParagraph()
    $doc.TrackRevisions = $true
    $p1 = $doc.Paragraphs.Item(2).Range
    $f = $p1.Duplicate
    $f.Find.Execute('sơ sài') | Out-Null
    $f.Text = 'chưa đầy đủ'
    $f = $p1.Duplicate
    $f.Find.Execute('và thiếu số liệu hiệu năng') | Out-Null
    $f.Delete() | Out-Null
    $f = $p1.Duplicate
    $f.Find.Execute('chức năng chính') | Out-Null
    $f.Font.Bold = 1
    $doc.TrackRevisions = $false
    $c = $doc.Comments.Add($doc.Paragraphs.Item(3).Range, 'Ít nhất 15 tài liệu, có tài liệu tiếng Anh.')
    $c.Replies.Add($c.Scope, 'Đã bổ sung 18 tài liệu.') | Out-Null
    Save-Doc $doc 'nhan-xet-theo-doi.docx'

    # 4. Composed (NFD) Vietnamese letters as pasted from some websites, symbols, a landscape
    #    page with narrow margins, superscript and subscript.
    $doc = $word.Documents.Add()
    $sel = $word.Selection
    $doc.PageSetup.Orientation = 1
    $doc.PageSetup.LeftMargin = $word.CentimetersToPoints(1.27)
    $doc.PageSetup.RightMargin = $word.CentimetersToPoints(1.27)
    $nfd = 'Tiếng Việt tổ hợp: Nguyễn Thị Ánh Tuyết học ở Đà Nẵng.'.Normalize([Text.NormalizationForm]::FormD)
    Para $sel $nfd -1
    $sel.TypeText('Công thức nước: H')
    $sel.Font.Subscript = 1; $sel.TypeText('2'); $sel.Font.Subscript = 0
    $sel.TypeText('O, diện tích 25 m')
    $sel.Font.Superscript = 1; $sel.TypeText('2'); $sel.Font.Superscript = 0
    $sel.TypeParagraph()
    $sel.Font.StrikeThrough = 1; $sel.TypeText('Giá cũ 150.000 đ'); $sel.Font.StrikeThrough = 0
    $sel.TypeText(' → giá mới 120.000 đ (giảm 20 %) © ™ ½')
    $sel.TypeParagraph()
    $sel.Font.Name = 'Arial'; $sel.Font.Size = 16
    $sel.TypeText('Chữ Arial cỡ 16')
    $sel.TypeParagraph()
    $sel.Font.Name = 'Times New Roman'; $sel.Font.Size = 12
    $sel.InsertBreak(7)
    $sel.TypeText('Trang hai: Hẹn gặp lại.')
    Save-Doc $doc 'chu-to-hop-ngang.docx'
}
finally {
    $word.UserName = $oldName
    $word.UserInitials = $oldInitials
    $word.Options.UseLocalUserInfo = $oldLocal
    $word.Quit([ref]0)
    [System.Runtime.InteropServices.Marshal]::ReleaseComObject($word) | Out-Null
    Remove-Item -Recurse -Force $tmp -ErrorAction SilentlyContinue
}
