import {type BaboonGeneratedLatest} from '../../../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BaboonInt64, BinTools, Lazy} from '../../../../BaboonSharedRuntime'
import {ContextBlocker, ContextBlocker_JsonCodec, ContextBlocker_UEBACodec} from '../../ContextBlocker'
import {ContextDecision, ContextDecision_JsonCodec, ContextDecision_UEBACodec} from '../../ContextDecision'
import {ContextEvidence, ContextEvidence_JsonCodec, ContextEvidence_UEBACodec} from '../../ContextEvidence'
import {ContextFinding, ContextFinding_JsonCodec, ContextFinding_UEBACodec} from '../../ContextFinding'
import {ContextFlow, ContextFlow_JsonCodec, ContextFlow_UEBACodec} from '../../ContextFlow'
import {ContextPass, ContextPass_JsonCodec, ContextPass_UEBACodec} from '../../ContextPass'
import {ContextTask, ContextTask_JsonCodec, ContextTask_UEBACodec} from '../../ContextTask'

export class Out implements BaboonGeneratedLatest {
    private readonly _project: string;
    private readonly _generation: bigint;
    private readonly _task: ContextTask;
    private readonly _flow: ContextFlow;
    private readonly _decisions: Array<ContextDecision>;
    private readonly _blockers: Array<ContextBlocker>;
    private readonly _findings: Array<ContextFinding>;
    private readonly _openPasses: Array<ContextPass>;
    private readonly _evidence: Array<ContextEvidence>;
    private readonly _historyCursor: string;
    private readonly _nextCursor: string | undefined;

    constructor(project: string, generation: bigint, task: ContextTask, flow: ContextFlow, decisions: Array<ContextDecision>, blockers: Array<ContextBlocker>, findings: Array<ContextFinding>, openPasses: Array<ContextPass>, evidence: Array<ContextEvidence>, historyCursor: string, nextCursor: string | undefined) {
        this._project = project
        this._generation = generation
        this._task = task
        this._flow = flow
        this._decisions = decisions
        this._blockers = blockers
        this._findings = findings
        this._openPasses = openPasses
        this._evidence = evidence
        this._historyCursor = historyCursor
        this._nextCursor = nextCursor
    }

    public get project(): string {
        return this._project;
    }
    public get generation(): bigint {
        return this._generation;
    }
    public get task(): ContextTask {
        return this._task;
    }
    public get flow(): ContextFlow {
        return this._flow;
    }
    public get decisions(): Array<ContextDecision> {
        return this._decisions;
    }
    public get blockers(): Array<ContextBlocker> {
        return this._blockers;
    }
    public get findings(): Array<ContextFinding> {
        return this._findings;
    }
    public get openPasses(): Array<ContextPass> {
        return this._openPasses;
    }
    public get evidence(): Array<ContextEvidence> {
        return this._evidence;
    }
    public get historyCursor(): string {
        return this._historyCursor;
    }
    public get nextCursor(): string | undefined {
        return this._nextCursor;
    }

    public toJSON(): Record<string, unknown> {
        return {
            project: this._project,
            generation: this._generation,
            task: this._task,
            flow: this._flow,
            decisions: this._decisions,
            blockers: this._blockers,
            findings: this._findings,
            openPasses: this._openPasses,
            evidence: this._evidence,
            historyCursor: this._historyCursor,
            nextCursor: this._nextCursor !== undefined ? this._nextCursor : undefined
        };
    }

    public with(overrides: {project?: string; generation?: bigint; task?: ContextTask; flow?: ContextFlow; decisions?: Array<ContextDecision>; blockers?: Array<ContextBlocker>; findings?: Array<ContextFinding>; openPasses?: Array<ContextPass>; evidence?: Array<ContextEvidence>; historyCursor?: string; nextCursor?: string | undefined}): Out {
        return new Out(
            'project' in overrides ? overrides.project! : this._project,
            'generation' in overrides ? overrides.generation! : this._generation,
            'task' in overrides ? overrides.task! : this._task,
            'flow' in overrides ? overrides.flow! : this._flow,
            'decisions' in overrides ? overrides.decisions! : this._decisions,
            'blockers' in overrides ? overrides.blockers! : this._blockers,
            'findings' in overrides ? overrides.findings! : this._findings,
            'openPasses' in overrides ? overrides.openPasses! : this._openPasses,
            'evidence' in overrides ? overrides.evidence! : this._evidence,
            'historyCursor' in overrides ? overrides.historyCursor! : this._historyCursor,
            'nextCursor' in overrides ? overrides.nextCursor! : this._nextCursor
        );
    }

    public static fromPlain(obj: {project: string; generation: bigint; task: ContextTask; flow: ContextFlow; decisions: Array<ContextDecision>; blockers: Array<ContextBlocker>; findings: Array<ContextFinding>; openPasses: Array<ContextPass>; evidence: Array<ContextEvidence>; historyCursor: string; nextCursor: string | undefined}): Out {
        return new Out(
            obj.project,
            obj.generation,
            obj.task,
            obj.flow,
            obj.decisions,
            obj.blockers,
            obj.findings,
            obj.openPasses,
            obj.evidence,
            obj.historyCursor,
            obj.nextCursor
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return Out.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return Out.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/TaskService/taskContext#out'
    public baboonTypeIdentifier() {
        return Out.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return Out.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return Out.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return Out.BaboonMinReaderVersions
    }
    public static jsonCodec(): Out_JsonCodec {
        return Out_JsonCodec.instance
    }
    public static binCodec(): Out_UEBACodec {
        return Out_UEBACodec.instance
    }
}

export class Out_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: Out): unknown {
        if (this !== Out_JsonCodec.lazyInstance.value) {
          return Out_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "project": value.project,
            "generation": value.generation.toString(),
            "task": ContextTask_JsonCodec.instance.encode(BaboonCodecContext.Default, value.task),
            "flow": ContextFlow_JsonCodec.instance.encode(BaboonCodecContext.Default, value.flow),
            "decisions": Array.from(value.decisions).map(item => ContextDecision_JsonCodec.instance.encode(BaboonCodecContext.Default, item)),
            "blockers": Array.from(value.blockers).map(item => ContextBlocker_JsonCodec.instance.encode(BaboonCodecContext.Default, item)),
            "findings": Array.from(value.findings).map(item => ContextFinding_JsonCodec.instance.encode(BaboonCodecContext.Default, item)),
            "openPasses": Array.from(value.openPasses).map(item => ContextPass_JsonCodec.instance.encode(BaboonCodecContext.Default, item)),
            "evidence": Array.from(value.evidence).map(item => ContextEvidence_JsonCodec.instance.encode(BaboonCodecContext.Default, item)),
            "historyCursor": value.historyCursor,
            "nextCursor": value.nextCursor === undefined ? null : value.nextCursor,
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): Out {
        if (this !== Out_JsonCodec .lazyInstance.value) {
            return Out_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new Out (
            obj["project"] as string,
            BaboonInt64.read(obj["generation"], "i64/u64"),
            ContextTask_JsonCodec.instance.decode(BaboonCodecContext.Default, obj["task"]),
            ContextFlow_JsonCodec.instance.decode(BaboonCodecContext.Default, obj["flow"]),
            (obj["decisions"] as unknown[]).map(item => ContextDecision_JsonCodec.instance.decode(BaboonCodecContext.Default, item)),
            (obj["blockers"] as unknown[]).map(item => ContextBlocker_JsonCodec.instance.decode(BaboonCodecContext.Default, item)),
            (obj["findings"] as unknown[]).map(item => ContextFinding_JsonCodec.instance.decode(BaboonCodecContext.Default, item)),
            (obj["openPasses"] as unknown[]).map(item => ContextPass_JsonCodec.instance.decode(BaboonCodecContext.Default, item)),
            (obj["evidence"] as unknown[]).map(item => ContextEvidence_JsonCodec.instance.decode(BaboonCodecContext.Default, item)),
            obj["historyCursor"] as string,
            obj["nextCursor"] === undefined || obj["nextCursor"] === null ? undefined : obj["nextCursor"] === undefined || obj["nextCursor"] === null ? undefined : obj["nextCursor"] as string,
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return Out_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return Out_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/TaskService/taskContext#out'
    public baboonTypeIdentifier() {
        return Out_JsonCodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new Out_JsonCodec())
    public static get instance(): Out_JsonCodec {
        return Out_JsonCodec.lazyInstance.value
    }
}

export class Out_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: Out, writer: BaboonBinWriter): void {
        if (this !== Out_UEBACodec.lazyInstance.value) {
            Out_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.project);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                
                BinTools.writeI64(buffer, value.generation);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 8)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                ContextTask_UEBACodec.instance.encode(ctx, value.task, buffer);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                ContextFlow_UEBACodec.instance.encode(ctx, value.flow, buffer);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeI32(buffer, Array.from(value.decisions).length);
            for (const item of value.decisions) {
                ContextDecision_UEBACodec.instance.encode(ctx, item, buffer);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeI32(buffer, Array.from(value.blockers).length);
            for (const item of value.blockers) {
                ContextBlocker_UEBACodec.instance.encode(ctx, item, buffer);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeI32(buffer, Array.from(value.findings).length);
            for (const item of value.findings) {
                ContextFinding_UEBACodec.instance.encode(ctx, item, buffer);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeI32(buffer, Array.from(value.openPasses).length);
            for (const item of value.openPasses) {
                ContextPass_UEBACodec.instance.encode(ctx, item, buffer);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeI32(buffer, Array.from(value.evidence).length);
            for (const item of value.evidence) {
                ContextEvidence_UEBACodec.instance.encode(ctx, item, buffer);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.historyCursor);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.nextCursor === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.nextCursor);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            writer.writeAll(buffer.toBytes());
        } else {
            BinTools.writeByte(writer, 0x00)
            BinTools.writeString(writer, value.project);
            BinTools.writeI64(writer, value.generation);
            ContextTask_UEBACodec.instance.encode(ctx, value.task, writer);
            ContextFlow_UEBACodec.instance.encode(ctx, value.flow, writer);
            BinTools.writeI32(writer, Array.from(value.decisions).length);
            for (const item of value.decisions) {
                ContextDecision_UEBACodec.instance.encode(ctx, item, writer);
            }
            BinTools.writeI32(writer, Array.from(value.blockers).length);
            for (const item of value.blockers) {
                ContextBlocker_UEBACodec.instance.encode(ctx, item, writer);
            }
            BinTools.writeI32(writer, Array.from(value.findings).length);
            for (const item of value.findings) {
                ContextFinding_UEBACodec.instance.encode(ctx, item, writer);
            }
            BinTools.writeI32(writer, Array.from(value.openPasses).length);
            for (const item of value.openPasses) {
                ContextPass_UEBACodec.instance.encode(ctx, item, writer);
            }
            BinTools.writeI32(writer, Array.from(value.evidence).length);
            for (const item of value.evidence) {
                ContextEvidence_UEBACodec.instance.encode(ctx, item, writer);
            }
            BinTools.writeString(writer, value.historyCursor);
            if (value.nextCursor === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.nextCursor);
            }
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): Out {
        if (this !== Out_UEBACodec .lazyInstance.value) {
            return Out_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 10);
        if (ctx.useIndices && indexCount !== 10) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const project = BinTools.readString(reader);
        const generation = BinTools.readI64(reader);
        const task = ContextTask_UEBACodec.instance.decode(ctx, reader);
        const flow = ContextFlow_UEBACodec.instance.decode(ctx, reader);
        const decisions = Array.from({ length: BinTools.readI32(reader) }, () => ContextDecision_UEBACodec.instance.decode(ctx, reader));
        const blockers = Array.from({ length: BinTools.readI32(reader) }, () => ContextBlocker_UEBACodec.instance.decode(ctx, reader));
        const findings = Array.from({ length: BinTools.readI32(reader) }, () => ContextFinding_UEBACodec.instance.decode(ctx, reader));
        const openPasses = Array.from({ length: BinTools.readI32(reader) }, () => ContextPass_UEBACodec.instance.decode(ctx, reader));
        const evidence = Array.from({ length: BinTools.readI32(reader) }, () => ContextEvidence_UEBACodec.instance.decode(ctx, reader));
        const historyCursor = BinTools.readString(reader);
        const nextCursor = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        return new Out(
            project,
            generation,
            task,
            flow,
            decisions,
            blockers,
            findings,
            openPasses,
            evidence,
            historyCursor,
            nextCursor,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return Out_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return Out_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/TaskService/taskContext#out'
    public baboonTypeIdentifier() {
        return Out_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new Out_UEBACodec())
    public static get instance(): Out_UEBACodec {
        return Out_UEBACodec.lazyInstance.value
    }
}