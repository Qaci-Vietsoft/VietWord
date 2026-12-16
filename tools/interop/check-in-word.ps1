# Opens every file of the interop corpus in VietWord's engine, edits and saves it (the
# roundtrip example), then opens the original and the saved file in Microsoft Word and compares
# what Word counts in each. WRD-F10.1, scenario "Mở lại bằng Microsoft Word".
#
#   powershell -ExecutionPolicy Bypass -File tools\interop\check-in-word.ps1
#
# Needs Microsoft Word on Windows and cargo. Writes target\interop\report.md and the saved files
# next to it. Word runs hidden and is closed at the end.

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$corpus = Join-Path $root 'crates\vw-docx\tests\fixtures\interop'
$out = Join-Path $root 'target\interop'
New-Item -ItemType Directory -Force $out | Out-Null

Push-Location $root
try {
    & cargo build -q -p vw-app --example roundtrip
    if ($LASTEXITCODE -ne 0) { throw 'cargo build failed' }
}
finally { Pop-Location }
$tool = Join-Path $root 'target\debug\examples\roundtrip.exe'

$marker = 'Đoạn này do VietWord thêm khi kiểm tra.'
$typed = '(đã sửa)'

function Get-Counts($doc) {
    [ordered]@{
        'Đoạn'            = $doc.Paragraphs.Count
        'Bảng'            = $doc.Tables.Count
        'Ảnh cùng dòng'   = $doc.InlineShapes.Count
        'Hình nổi'        = $doc.Shapes.Count
        'Liên kết'        = $doc.Hyperlinks.Count
        'Chú thích'       = $doc.Footnotes.Count
        'Bình luận'       = $doc.Comments.Count
        'Thay đổi'        = $doc.Revisions.Count
        'Mục danh sách'   = $doc.ListParagraphs.Count
        'Trang'           = $doc.ComputeStatistics(2)
    }
}

$word = New-Object -ComObject Word.Application
$word.Visible = $false
$word.DisplayAlerts = 0
$version = $word.Version
$lines = @('| Tệp | Word mở tệp đã lưu | Chữ sửa và đoạn thêm | Khác bản gốc |', '|---|---|---|---|')
$details = @()
try {
    foreach ($f in Get-ChildItem -Recurse -Filter *.docx $corpus) {
        $saved = Join-Path $out ($f.BaseName + '.vietword.docx')
        & $tool $f.FullName $saved | Out-Null
        if ($LASTEXITCODE -ne 0) {
            $lines += "| $($f.Name) | VietWord không lưu được | — | — |"
            continue
        }
        $a = $word.Documents.Open($f.FullName, $false, $true, $false)
        $before = Get-Counts $a
        $a.Close([ref]0)
        try {
            $b = $word.Documents.Open($saved, $false, $true, $false)
        }
        catch {
            $lines += "| $($f.Name) | **Lỗi**: $($_.Exception.Message) | — | — |"
            continue
        }
        $after = Get-Counts $b
        $text = $b.Content.Text
        $b.Close([ref]0)
        $edited = ($text.Contains($marker)) -and ($text.Contains($typed))
        $diff = @()
        foreach ($k in $before.Keys) {
            $want = $before[$k]
            if ($k -eq 'Đoạn') { $want = $want + 1 }
            if ($after[$k] -ne $want) { $diff += "$k $($before[$k]) → $($after[$k])" }
        }
        $diffText = if ($diff.Count -eq 0) { 'không' } else { $diff -join '; ' }
        $editText = if ($edited) { 'có' } else { '**không thấy**' }
        $lines += "| $($f.Name) | mở được | $editText | $diffText |"
        $details += "### $($f.Name)"
        $details += ''
        $details += '| Đếm trong Word | Bản gốc | Sau khi VietWord lưu |'
        $details += '|---|---|---|'
        foreach ($k in $before.Keys) { $details += "| $k | $($before[$k]) | $($after[$k]) |" }
        $details += ''
    }
}
finally {
    $word.Quit([ref]0)
    [System.Runtime.InteropServices.Marshal]::ReleaseComObject($word) | Out-Null
}
$report = @("# Kiểm tra mở lại bằng Microsoft Word", '', "Word $version, $(Get-Date -Format 'yyyy-MM-dd HH:mm')", '') + $lines + @('', '"Đoạn" của bản đã lưu được so với bản gốc cộng một đoạn VietWord thêm.', '') + $details
$path = Join-Path $out 'report.md'
[IO.File]::WriteAllLines($path, $report, (New-Object System.Text.UTF8Encoding $false))
Write-Output "Báo cáo: $path"
