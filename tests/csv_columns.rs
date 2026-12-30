#[test]
fn a_dot_grouped_column_next_to_decimal_commas_is_thousands() {
    let table = atlas_chart::csv::Table::parse(
        "month;units;price;big\nJan;1.250;12,50;1.234.567\nFeb;980;9,75;2.000.000\n",
    )
    .unwrap();
    assert_eq!(table.numbers(1).unwrap(), [1250.0, 980.0]);
    assert_eq!(table.numbers(3).unwrap(), [1_234_567.0, 2_000_000.0]);
    assert_eq!(table.numeric_columns(), [1, 2, 3]);
    // With nothing to say otherwise, a dot is still a decimal point.
    let plain = atlas_chart::csv::Table::parse("x,y\na,1.250\nb,0.125\n").unwrap();
    assert_eq!(plain.numbers(1).unwrap(), [1.25, 0.125]);
}
