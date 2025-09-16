use reqwest::Client;
use serde_json::json;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::Semaphore;
use tokio::time::sleep;

#[derive(Debug)]
struct TestResults {
    total_requests: u32,
    successful_requests: u32,
    failed_requests: u32,
    total_duration: Duration,
    requests_per_second: f64,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("🧪 Iniciando teste de carga para API CRUD Rust");
    println!("📊 Configuração do teste:");
    println!("   - Total de requisições: 10,000");
    println!("   - Concorrência máxima: 500");
    println!("   - Endpoint: POST /api/register");
    println!();

    // Aguardar um pouco para garantir que a API esteja rodando
    println!("⏳ Aguardando 3 segundos para garantir que a API esteja pronta...");
    sleep(Duration::from_secs(3)).await;

    // Configuração do teste
    const TOTAL_REQUESTS: u32 = 10_000;
    const MAX_CONCURRENT: usize = 500;
    const BASE_URL: &str = "http://127.0.0.1:8080";

    // Contadores atômicos para thread-safety
    let successful_requests = Arc::new(AtomicU32::new(0));
    let failed_requests = Arc::new(AtomicU32::new(0));
    let completed_requests = Arc::new(AtomicU32::new(0));

    // Semáforo para controlar concorrência
    let semaphore = Arc::new(Semaphore::new(MAX_CONCURRENT));

    // Cliente HTTP reutilizável
    let client = Arc::new(
        Client::builder()
            .timeout(Duration::from_secs(30))
            .build()?,
    );

    println!("🚀 Iniciando teste...");
    let start_time = Instant::now();

    // Criar tasks para todas as requisições
    let mut tasks = Vec::new();
    
    for i in 1..=TOTAL_REQUESTS {
        let semaphore = semaphore.clone();
        let client = client.clone();
        let successful_requests = successful_requests.clone();
        let failed_requests = failed_requests.clone();
        let completed_requests = completed_requests.clone();

        let task = tokio::spawn(async move {
            // Adquirir permissão do semáforo
            let _permit = semaphore.acquire().await.unwrap();

            // Dados únicos para cada usuário
            let username = format!("user{}", i);
            let password = format!("password{}", i);

            let request_body = json!({
                "username": username,
                "password": password
            });

            // Fazer a requisição
            let result = client
                .post(&format!("{}/api/register", BASE_URL))
                .json(&request_body)
                .send()
                .await;

            match result {
                Ok(response) => {
                    if response.status().is_success() {
                        successful_requests.fetch_add(1, Ordering::Relaxed);
                    } else {
                        failed_requests.fetch_add(1, Ordering::Relaxed);
                        if i <= 10 {
                            // Log dos primeiros 10 erros para debug
                            eprintln!("❌ Erro na requisição {}: Status {}", i, response.status());
                        }
                    }
                }
                Err(e) => {
                    failed_requests.fetch_add(1, Ordering::Relaxed);
                    if i <= 10 {
                        // Log dos primeiros 10 erros para debug
                        eprintln!("❌ Erro na requisição {}: {}", i, e);
                    }
                }
            }

            let completed = completed_requests.fetch_add(1, Ordering::Relaxed) + 1;
            
            // Log de progresso a cada 1000 requisições
            if completed % 1000 == 0 {
                println!("📈 Progresso: {}/{} requisições completadas", completed, TOTAL_REQUESTS);
            }
        });

        tasks.push(task);
    }

    // Aguardar todas as tasks completarem
    for task in tasks {
        task.await?;
    }

    let total_duration = start_time.elapsed();

    // Calcular resultados
    let successful = successful_requests.load(Ordering::Relaxed);
    let failed = failed_requests.load(Ordering::Relaxed);
    let requests_per_second = TOTAL_REQUESTS as f64 / total_duration.as_secs_f64();

    let results = TestResults {
        total_requests: TOTAL_REQUESTS,
        successful_requests: successful,
        failed_requests: failed,
        total_duration,
        requests_per_second,
    };

    print_results(&results);

    Ok(())
}

fn print_results(results: &TestResults) {
    println!();
    println!("🎯 =================== RESULTADOS DO TESTE ===================");
    println!();
    println!("📊 Estatísticas Gerais:");
    println!("   • Total de requisições:     {}", results.total_requests);
    println!("   • Requisições bem-sucedidas: {}", results.successful_requests);
    println!("   • Requisições falharam:      {}", results.failed_requests);
    println!();
    
    println!("⏱️  Performance:");
    println!("   • Tempo total:               {:.2} segundos", results.total_duration.as_secs_f64());
    println!("   • Requisições por segundo:   {:.2} req/s", results.requests_per_second);
    println!("   • Tempo médio por requisição: {:.2} ms", 
        (results.total_duration.as_millis() as f64) / (results.total_requests as f64));
    println!();

    println!("📈 Taxa de Sucesso:");
    let success_rate = (results.successful_requests as f64 / results.total_requests as f64) * 100.0;
    let failure_rate = (results.failed_requests as f64 / results.total_requests as f64) * 100.0;
    
    println!("   • Taxa de sucesso:           {:.2}%", success_rate);
    println!("   • Taxa de falha:             {:.2}%", failure_rate);
    println!();

    // Análise da performance
    println!("🔍 Análise:");
    if success_rate >= 99.0 {
        println!("   ✅ Excelente! A API demonstrou alta confiabilidade.");
    } else if success_rate >= 95.0 {
        println!("   ✅ Boa performance, algumas falhas ocasionais.");
    } else if success_rate >= 90.0 {
        println!("   ⚠️  Performance moderada, considere otimizações.");
    } else {
        println!("   ❌ Performance baixa, requer investigação.");
    }

    if results.requests_per_second >= 1000.0 {
        println!("   🚀 Throughput excelente (>1000 req/s)!");
    } else if results.requests_per_second >= 500.0 {
        println!("   📈 Bom throughput (>500 req/s).");
    } else if results.requests_per_second >= 100.0 {
        println!("   📊 Throughput moderado (>100 req/s).");
    } else {
        println!("   ⚠️  Throughput baixo (<100 req/s), considere otimizações.");
    }

    println!();
    println!("============================================================");
}
