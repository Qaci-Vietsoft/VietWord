# User story: <ID> <Tên ngắn>

**Là** <persona cụ thể>, **tôi muốn** <hành động>, **để** <giá trị đo được>.

| Thuộc tính | Giá trị |
|---|---|
| Tính năng | <APP>-Fx.y |
| Ưu tiên | Must / Should / Could |
| Ước lượng | S / M / L |
| Phụ thuộc | |

## Tiêu chí chấp nhận (viết dạng OpenSpec để copy vào spec)

```markdown
### Requirement: <Tên> (<APP>-Fx.y)
Hệ thống SHALL ...

#### Scenario: <Trường hợp thành công>
- **GIVEN** ...
- **WHEN** ...
- **THEN** ...

#### Scenario: <Trường hợp lỗi / biên>
- **GIVEN** ...
- **WHEN** ...
- **THEN** ...

#### Scenario: <Trường hợp tiếng Việt>
- **GIVEN** ...
- **WHEN** ...
- **THEN** ...
```

## Checklist INVEST
- [ ] Independent: làm được độc lập
- [ ] Negotiable: còn chỗ thương lượng cách làm
- [ ] Valuable: có giá trị cho persona
- [ ] Estimable: ước lượng được
- [ ] Small: xong trong 1 sprint
- [ ] Testable: QA viết test được từ scenario
