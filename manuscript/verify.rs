use std::collections::BTreeMap;

// Exact polynomial arithmetic for the cumulant coefficients.
// A monomial is a sorted list of its variable indices, with repetitions.
type Poly = BTreeMap<Vec<usize>, i128>;
type Uni = Vec<i128>;

fn choose(n: usize, k: usize) -> i128 {
    if k > n { return 0; }
    (0..k).fold(1, |a, j| a * (n-j) as i128 / (j+1) as i128)
}
fn add_term(p: &mut Poly, mut m: Vec<usize>, c: i128) {
    m.sort_unstable();
    *p.entry(m).or_default() += c;
}
fn step(n: usize, p: &Poly) -> Poly {
    let mut q = Poly::new(); // Twice R_(n+1), avoiding fractional intermediates.
    for k in 1..n { add_term(&mut q, vec![k+1, n+1-k, n], -2*choose(n,k)); }
    for (m, &c) in p {
        for i in 0..m.len() {
            for j in i+1..m.len() {
                let mut t=m.clone(); t[i]+=1; t[j]+=1;
                add_term(&mut q,t,2*c);
            }
            for l in 1..m[i] {
                let mut t=m.clone(); let a=t.remove(i);
                t.extend([l+1,a+1-l]);
                add_term(&mut q,t,-c*choose(a,l));
            }
        }
    }
    q.retain(|_,c| *c != 0);
    for c in q.values_mut() { assert_eq!(*c % 2,0); *c/=2; }
    q
}
fn coefficient(p: &Poly,n: usize) -> Poly {
    let mut q=Poly::new();
    for (m,&c) in p {
        if m.iter().filter(|&&v| v==n).count()==1 {
            add_term(&mut q,m.iter().copied().filter(|&v|v!=n).collect(),c);
        }
    }
    q
}
fn expected(terms: &[(i128,&[usize])]) -> Poly {
    let mut p=Poly::new();
    for &(c,m) in terms { add_term(&mut p,m.to_vec(),c); }
    p
}
fn trim(mut a: Uni)->Uni { while a.last()==Some(&0) {a.pop();} a }
fn add(a:&Uni,b:&Uni)->Uni {
    let mut c=vec![0;a.len().max(b.len())];
    for (i,x) in a.iter().enumerate(){c[i]+=x;}
    for (i,x) in b.iter().enumerate(){c[i]+=x;}
    trim(c)
}
fn scale(a:&Uni,k:i128)->Uni { trim(a.iter().map(|x|x*k).collect()) }
fn mul(a:&Uni,b:&Uni)->Uni {
    if a.is_empty()||b.is_empty(){return vec![];}
    let mut c=vec![0;a.len()+b.len()-1];
    for (i,x) in a.iter().enumerate(){for(j,y)in b.iter().enumerate(){c[i+j]+=x*y;}}
    trim(c)
}
fn gcd(mut a:i128,mut b:i128)->i128 {a=a.abs();b=b.abs();while b!=0{(a,b)=(b,a%b);}a}
fn evaluate(a:&Uni,num:i128,den:i128)->(i128,i128){
    let d=a.len()-1;
    let v=a.iter().enumerate().map(|(i,c)|c*num.pow(i as u32)*den.pow((d-i)as u32)).sum::<i128>();
    let w=den.pow(d as u32);let g=gcd(v,w);(v/g,w/g)
}
fn main() {
    let mut r=Poly::new();
    let e6=expected(&[(-210,&[3,5]),(-140,&[4,4])]);
    let e8=expected(&[(-504,&[3,7]),(-1008,&[4,6]),(-630,&[5,5])]);
    let e10=expected(&[(-990,&[3,9]),(-2640,&[4,8]),(-4620,&[5,7]),(-2772,&[6,6])]);
    for n in 2..=10 {
        r=step(n,&r);
        assert!(r.keys().all(|m|m.iter().sum::<usize>()==2*(n+1)));
        if let Some(e)=match n {6=>Some(&e6),8=>Some(&e8),10=>Some(&e10),_=>None}{
            assert_eq!(&coefficient(&r,n),e);
        }
    }
    println!("PASS: exact recurrence R_2 through R_11; coefficients a_6, a_8, a_10.");
    println!("a_6 = -210 T_3 T_5 - 140 T_4^2");
    println!("a_8 = -504 T_3 T_7 - 1008 T_4 T_6 - 630 T_5^2");
    println!("a_10 = -990 T_3 T_9 - 2640 T_4 T_8 - 4620 T_5 T_7 - 2772 T_6^2");
    let mut moments=vec![vec![];9]; moments[0]=vec![1];
    for n in (2..=8).step_by(2){moments[n]=vec![0,1];}
    let mut cumulants=vec![vec![];9];
    for n in 1..=8 {
        let mut c=moments[n].clone();
        for k in 1..n {c=add(&c,&scale(&mul(&cumulants[k],&moments[n-k]),-choose(n-1,k-1)));}
        cumulants[n]=c;
    }
    for n in [1,3,5,7]{assert!(cumulants[n].is_empty());}
    for (n,c) in [(2,vec![0,1]),(4,vec![0,1,-3]),(6,vec![0,1,-15,30]),(8,vec![0,1,-63,420,-630])]{
        assert_eq!(cumulants[n],c);
        println!("K_{n}: coefficients in ascending powers of p = {c:?}");
    }
    let q=vec![41,-1950,18165,-56700,56700];
    let cancellation=add(&scale(&mul(&cumulants[6],&cumulants[6]),21),&scale(&mul(&cumulants[4],&cumulants[8]),20));
    assert_eq!(cancellation,mul(&vec![0,0,1],&q));
    println!("PASS: 21 K_6^2 + 20 K_4 K_8 = p^2 Q(p), as a polynomial identity.");
    let a=evaluate(&q,1,100);let b=evaluate(&q,1,20);
    assert!(a.0>0&&b.0<0);
    println!("Q(1/100) = {}/{} > 0",a.0,a.1);
    println!("Q(1/20) = {}/{} < 0",b.0,b.1);
    println!("PASS: finite arithmetic assertions complete; root existence follows by continuity.");
}
