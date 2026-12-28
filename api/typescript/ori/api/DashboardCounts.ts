import {type BaboonGeneratedLatest} from '../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BaboonInt64, BinTools, Lazy} from '../../BaboonSharedRuntime'

export class DashboardCounts implements BaboonGeneratedLatest {
    private readonly _openTasks: bigint;
    private readonly _openDecisions: bigint;
    private readonly _answeredDecisions: bigint | undefined;
    private readonly _allDecisions: bigint | undefined;
    private readonly _blocked: bigint;
    private readonly _inProgress: bigint;
    private readonly _needsInput: bigint;
    private readonly _runningFlows: bigint;
    private readonly _waitingFlows: bigint | undefined;
    private readonly _attention: bigint;
    private readonly _states: Record<string, bigint>;
    private readonly _projects: bigint;
    private readonly _activeProjects: bigint;
    private readonly _allTasks: bigint | undefined;
    private readonly _archivedTasks: bigint | undefined;
    private readonly _artifacts: bigint | undefined;
    private readonly _flows: bigint | undefined;

    constructor(openTasks: bigint, openDecisions: bigint, answeredDecisions: bigint | undefined, allDecisions: bigint | undefined, blocked: bigint, inProgress: bigint, needsInput: bigint, runningFlows: bigint, waitingFlows: bigint | undefined, attention: bigint, states: Record<string, bigint>, projects: bigint, activeProjects: bigint, allTasks: bigint | undefined, archivedTasks: bigint | undefined, artifacts: bigint | undefined, flows: bigint | undefined) {
        this._openTasks = openTasks
        this._openDecisions = openDecisions
        this._answeredDecisions = answeredDecisions
        this._allDecisions = allDecisions
        this._blocked = blocked
        this._inProgress = inProgress
        this._needsInput = needsInput
        this._runningFlows = runningFlows
        this._waitingFlows = waitingFlows
        this._attention = attention
        this._states = states
        this._projects = projects
        this._activeProjects = activeProjects
        this._allTasks = allTasks
        this._archivedTasks = archivedTasks
        this._artifacts = artifacts
        this._flows = flows
    }

    public get openTasks(): bigint {
        return this._openTasks;
    }
    public get openDecisions(): bigint {
        return this._openDecisions;
    }
    public get answeredDecisions(): bigint | undefined {
        return this._answeredDecisions;
    }
    public get allDecisions(): bigint | undefined {
        return this._allDecisions;
    }
    public get blocked(): bigint {
        return this._blocked;
    }
    public get inProgress(): bigint {
        return this._inProgress;
    }
    public get needsInput(): bigint {
        return this._needsInput;
    }
    public get runningFlows(): bigint {
        return this._runningFlows;
    }
    public get waitingFlows(): bigint | undefined {
        return this._waitingFlows;
    }
    public get attention(): bigint {
        return this._attention;
    }
    public get states(): Record<string, bigint> {
        return this._states;
    }
    public get projects(): bigint {
        return this._projects;
    }
    public get activeProjects(): bigint {
        return this._activeProjects;
    }
    public get allTasks(): bigint | undefined {
        return this._allTasks;
    }
    public get archivedTasks(): bigint | undefined {
        return this._archivedTasks;
    }
    public get artifacts(): bigint | undefined {
        return this._artifacts;
    }
    public get flows(): bigint | undefined {
        return this._flows;
    }

    public toJSON(): Record<string, unknown> {
        return {
            openTasks: this._openTasks,
            openDecisions: this._openDecisions,
            answeredDecisions: this._answeredDecisions !== undefined ? this._answeredDecisions : undefined,
            allDecisions: this._allDecisions !== undefined ? this._allDecisions : undefined,
            blocked: this._blocked,
            inProgress: this._inProgress,
            needsInput: this._needsInput,
            runningFlows: this._runningFlows,
            waitingFlows: this._waitingFlows !== undefined ? this._waitingFlows : undefined,
            attention: this._attention,
            states: this._states,
            projects: this._projects,
            activeProjects: this._activeProjects,
            allTasks: this._allTasks !== undefined ? this._allTasks : undefined,
            archivedTasks: this._archivedTasks !== undefined ? this._archivedTasks : undefined,
            artifacts: this._artifacts !== undefined ? this._artifacts : undefined,
            flows: this._flows !== undefined ? this._flows : undefined
        };
    }

    public with(overrides: {openTasks?: bigint; openDecisions?: bigint; answeredDecisions?: bigint | undefined; allDecisions?: bigint | undefined; blocked?: bigint; inProgress?: bigint; needsInput?: bigint; runningFlows?: bigint; waitingFlows?: bigint | undefined; attention?: bigint; states?: Record<string, bigint>; projects?: bigint; activeProjects?: bigint; allTasks?: bigint | undefined; archivedTasks?: bigint | undefined; artifacts?: bigint | undefined; flows?: bigint | undefined}): DashboardCounts {
        return new DashboardCounts(
            'openTasks' in overrides ? overrides.openTasks! : this._openTasks,
            'openDecisions' in overrides ? overrides.openDecisions! : this._openDecisions,
            'answeredDecisions' in overrides ? overrides.answeredDecisions! : this._answeredDecisions,
            'allDecisions' in overrides ? overrides.allDecisions! : this._allDecisions,
            'blocked' in overrides ? overrides.blocked! : this._blocked,
            'inProgress' in overrides ? overrides.inProgress! : this._inProgress,
            'needsInput' in overrides ? overrides.needsInput! : this._needsInput,
            'runningFlows' in overrides ? overrides.runningFlows! : this._runningFlows,
            'waitingFlows' in overrides ? overrides.waitingFlows! : this._waitingFlows,
            'attention' in overrides ? overrides.attention! : this._attention,
            'states' in overrides ? overrides.states! : this._states,
            'projects' in overrides ? overrides.projects! : this._projects,
            'activeProjects' in overrides ? overrides.activeProjects! : this._activeProjects,
            'allTasks' in overrides ? overrides.allTasks! : this._allTasks,
            'archivedTasks' in overrides ? overrides.archivedTasks! : this._archivedTasks,
            'artifacts' in overrides ? overrides.artifacts! : this._artifacts,
            'flows' in overrides ? overrides.flows! : this._flows
        );
    }

    public static fromPlain(obj: {openTasks: bigint; openDecisions: bigint; answeredDecisions: bigint | undefined; allDecisions: bigint | undefined; blocked: bigint; inProgress: bigint; needsInput: bigint; runningFlows: bigint; waitingFlows: bigint | undefined; attention: bigint; states: Record<string, bigint>; projects: bigint; activeProjects: bigint; allTasks: bigint | undefined; archivedTasks: bigint | undefined; artifacts: bigint | undefined; flows: bigint | undefined}): DashboardCounts {
        return new DashboardCounts(
            obj.openTasks,
            obj.openDecisions,
            obj.answeredDecisions,
            obj.allDecisions,
            obj.blocked,
            obj.inProgress,
            obj.needsInput,
            obj.runningFlows,
            obj.waitingFlows,
            obj.attention,
            obj.states,
            obj.projects,
            obj.activeProjects,
            obj.allTasks,
            obj.archivedTasks,
            obj.artifacts,
            obj.flows
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return DashboardCounts.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return DashboardCounts.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#DashboardCounts'
    public baboonTypeIdentifier() {
        return DashboardCounts.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return DashboardCounts.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return DashboardCounts.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return DashboardCounts.BaboonMinReaderVersions
    }
    public static jsonCodec(): DashboardCounts_JsonCodec {
        return DashboardCounts_JsonCodec.instance
    }
    public static binCodec(): DashboardCounts_UEBACodec {
        return DashboardCounts_UEBACodec.instance
    }
}

export class DashboardCounts_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: DashboardCounts): unknown {
        if (this !== DashboardCounts_JsonCodec.lazyInstance.value) {
          return DashboardCounts_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "openTasks": value.openTasks.toString(),
            "openDecisions": value.openDecisions.toString(),
            "answeredDecisions": value.answeredDecisions === undefined ? null : value.answeredDecisions.toString(),
            "allDecisions": value.allDecisions === undefined ? null : value.allDecisions.toString(),
            "blocked": value.blocked.toString(),
            "inProgress": value.inProgress.toString(),
            "needsInput": value.needsInput.toString(),
            "runningFlows": value.runningFlows.toString(),
            "waitingFlows": value.waitingFlows === undefined ? null : value.waitingFlows.toString(),
            "attention": value.attention.toString(),
            "states": Object.fromEntries(Object.entries(value.states).map(([k, v]) => [k, v.toString()])),
            "projects": value.projects.toString(),
            "activeProjects": value.activeProjects.toString(),
            "allTasks": value.allTasks === undefined ? null : value.allTasks.toString(),
            "archivedTasks": value.archivedTasks === undefined ? null : value.archivedTasks.toString(),
            "artifacts": value.artifacts === undefined ? null : value.artifacts.toString(),
            "flows": value.flows === undefined ? null : value.flows.toString(),
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): DashboardCounts {
        if (this !== DashboardCounts_JsonCodec .lazyInstance.value) {
            return DashboardCounts_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new DashboardCounts (
            BaboonInt64.read(obj["openTasks"], "i64/u64"),
            BaboonInt64.read(obj["openDecisions"], "i64/u64"),
            obj["answeredDecisions"] === undefined || obj["answeredDecisions"] === null ? undefined : obj["answeredDecisions"] === undefined || obj["answeredDecisions"] === null ? undefined : BaboonInt64.read(obj["answeredDecisions"], "i64/u64"),
            obj["allDecisions"] === undefined || obj["allDecisions"] === null ? undefined : obj["allDecisions"] === undefined || obj["allDecisions"] === null ? undefined : BaboonInt64.read(obj["allDecisions"], "i64/u64"),
            BaboonInt64.read(obj["blocked"], "i64/u64"),
            BaboonInt64.read(obj["inProgress"], "i64/u64"),
            BaboonInt64.read(obj["needsInput"], "i64/u64"),
            BaboonInt64.read(obj["runningFlows"], "i64/u64"),
            obj["waitingFlows"] === undefined || obj["waitingFlows"] === null ? undefined : obj["waitingFlows"] === undefined || obj["waitingFlows"] === null ? undefined : BaboonInt64.read(obj["waitingFlows"], "i64/u64"),
            BaboonInt64.read(obj["attention"], "i64/u64"),
            Object.fromEntries(Object.entries(obj["states"] as Record<string, unknown>).map(([k, v]) => [k, BaboonInt64.read(v, "i64/u64")])),
            BaboonInt64.read(obj["projects"], "i64/u64"),
            BaboonInt64.read(obj["activeProjects"], "i64/u64"),
            obj["allTasks"] === undefined || obj["allTasks"] === null ? undefined : obj["allTasks"] === undefined || obj["allTasks"] === null ? undefined : BaboonInt64.read(obj["allTasks"], "i64/u64"),
            obj["archivedTasks"] === undefined || obj["archivedTasks"] === null ? undefined : obj["archivedTasks"] === undefined || obj["archivedTasks"] === null ? undefined : BaboonInt64.read(obj["archivedTasks"], "i64/u64"),
            obj["artifacts"] === undefined || obj["artifacts"] === null ? undefined : obj["artifacts"] === undefined || obj["artifacts"] === null ? undefined : BaboonInt64.read(obj["artifacts"], "i64/u64"),
            obj["flows"] === undefined || obj["flows"] === null ? undefined : obj["flows"] === undefined || obj["flows"] === null ? undefined : BaboonInt64.read(obj["flows"], "i64/u64"),
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return DashboardCounts_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return DashboardCounts_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#DashboardCounts'
    public baboonTypeIdentifier() {
        return DashboardCounts_JsonCodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new DashboardCounts_JsonCodec())
    public static get instance(): DashboardCounts_JsonCodec {
        return DashboardCounts_JsonCodec.lazyInstance.value
    }
}

export class DashboardCounts_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: DashboardCounts, writer: BaboonBinWriter): void {
        if (this !== DashboardCounts_UEBACodec.lazyInstance.value) {
            DashboardCounts_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
            {
                const before = buffer.position();
                
                BinTools.writeI64(buffer, value.openTasks);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 8)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                
                BinTools.writeI64(buffer, value.openDecisions);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 8)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.answeredDecisions === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI64(buffer, value.answeredDecisions);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!([9, 1].includes(length))) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.allDecisions === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI64(buffer, value.allDecisions);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!([9, 1].includes(length))) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                
                BinTools.writeI64(buffer, value.blocked);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 8)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                
                BinTools.writeI64(buffer, value.inProgress);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 8)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                
                BinTools.writeI64(buffer, value.needsInput);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 8)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                
                BinTools.writeI64(buffer, value.runningFlows);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 8)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.waitingFlows === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI64(buffer, value.waitingFlows);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!([9, 1].includes(length))) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                
                BinTools.writeI64(buffer, value.attention);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 8)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                {
                const entries = Object.entries(value.states);
                BinTools.writeI32(buffer, entries.length);
                for (const [k, v] of entries) {
                    BinTools.writeString(buffer, k);
                    BinTools.writeI64(buffer, v);
                }
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                
                BinTools.writeI64(buffer, value.projects);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 8)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                
                BinTools.writeI64(buffer, value.activeProjects);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 8)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.allTasks === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI64(buffer, value.allTasks);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!([9, 1].includes(length))) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.archivedTasks === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI64(buffer, value.archivedTasks);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!([9, 1].includes(length))) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.artifacts === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI64(buffer, value.artifacts);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!([9, 1].includes(length))) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.flows === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI64(buffer, value.flows);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!([9, 1].includes(length))) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            writer.writeAll(buffer.toBytes());
        } else {
            BinTools.writeByte(writer, 0x00)
            BinTools.writeI64(writer, value.openTasks);
            BinTools.writeI64(writer, value.openDecisions);
            if (value.answeredDecisions === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI64(writer, value.answeredDecisions);
            }
            if (value.allDecisions === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI64(writer, value.allDecisions);
            }
            BinTools.writeI64(writer, value.blocked);
            BinTools.writeI64(writer, value.inProgress);
            BinTools.writeI64(writer, value.needsInput);
            BinTools.writeI64(writer, value.runningFlows);
            if (value.waitingFlows === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI64(writer, value.waitingFlows);
            }
            BinTools.writeI64(writer, value.attention);
            {
                const entries = Object.entries(value.states);
                BinTools.writeI32(writer, entries.length);
                for (const [k, v] of entries) {
                    BinTools.writeString(writer, k);
                    BinTools.writeI64(writer, v);
                }
            }
            BinTools.writeI64(writer, value.projects);
            BinTools.writeI64(writer, value.activeProjects);
            if (value.allTasks === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI64(writer, value.allTasks);
            }
            if (value.archivedTasks === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI64(writer, value.archivedTasks);
            }
            if (value.artifacts === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI64(writer, value.artifacts);
            }
            if (value.flows === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI64(writer, value.flows);
            }
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): DashboardCounts {
        if (this !== DashboardCounts_UEBACodec .lazyInstance.value) {
            return DashboardCounts_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 8);
        if (ctx.useIndices && indexCount !== 8) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const openTasks = BinTools.readI64(reader);
        const openDecisions = BinTools.readI64(reader);
        const answeredDecisions = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readI64(reader));
        const allDecisions = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readI64(reader));
        const blocked = BinTools.readI64(reader);
        const inProgress = BinTools.readI64(reader);
        const needsInput = BinTools.readI64(reader);
        const runningFlows = BinTools.readI64(reader);
        const waitingFlows = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readI64(reader));
        const attention = BinTools.readI64(reader);
        const states = Object.fromEntries(Array.from({ length: BinTools.readI32(reader) }, () => [BinTools.readString(reader), BinTools.readI64(reader)] as const));
        const projects = BinTools.readI64(reader);
        const activeProjects = BinTools.readI64(reader);
        const allTasks = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readI64(reader));
        const archivedTasks = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readI64(reader));
        const artifacts = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readI64(reader));
        const flows = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readI64(reader));
        return new DashboardCounts(
            openTasks,
            openDecisions,
            answeredDecisions,
            allDecisions,
            blocked,
            inProgress,
            needsInput,
            runningFlows,
            waitingFlows,
            attention,
            states,
            projects,
            activeProjects,
            allTasks,
            archivedTasks,
            artifacts,
            flows,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return DashboardCounts_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return DashboardCounts_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#DashboardCounts'
    public baboonTypeIdentifier() {
        return DashboardCounts_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new DashboardCounts_UEBACodec())
    public static get instance(): DashboardCounts_UEBACodec {
        return DashboardCounts_UEBACodec.lazyInstance.value
    }
}