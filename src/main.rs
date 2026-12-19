fn epsilon_gaussian(orders:&[f64],sigma:f64,steps:u64,delta:f64)->Result<(f64,f64),String>{if orders.is_empty()||!sigma.is_finite()||sigma<=0.0||steps==0||!(0.0..1.0).contains(&delta){return Err("require sigma>0, steps>0, delta in (0,1)".into())}let mut best=(f64::INFINITY,0.0);for &a in orders{if !a.is_finite()||a<=1.0{return Err("Renyi orders must exceed 1".into())}let rdp=steps as f64*a/(2.0*sigma*sigma);let eps=rdp+(-delta.ln())/(a-1.0);if eps<best.0{best=(eps,a)}}if !best.0.is_finite(){return Err("non-finite epsilon".into())}Ok(best)}
fn main(){let orders:Vec<f64>=(2..=128).map(|x|x as f64).collect();match epsilon_gaussian(&orders,1.2,10000,1e-6){Ok((e,a))=>println!("epsilon={e:.6} minimizing_order={a}"),Err(e)=>{eprintln!("{e}");std::process::exit(2)}}}


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn invalid_inputs() {
        assert!(epsilon_gaussian(&[], 1.0, 1, 0.01).is_err());
        assert!(epsilon_gaussian(&[2.0], f64::NAN, 1, 0.01).is_err());
        assert!(epsilon_gaussian(&[f64::INFINITY], 1.0, 1, 0.01).is_err());
    }
    #[test]
    fn known_bound() {
        let (eps, order) = epsilon_gaussian(&[2.0], 1.0, 1, 0.01).unwrap();
        assert!((eps - (1.0_f64 - 0.01_f64.ln())).abs() < 1e-10);
        assert_eq!(order, 2.0);
    }
}
